//! Linhas de CPU compartilhadas pela importação (spec TR, regra 1). O número de fotos em voo fica
//! limitado pelo orçamento de RAM calculado antes de cada lote.

use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock, PoisonError};

use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

/// Máximo de trabalhos de foto concorrentes: limitado pelo paralelismo de CPU disponível.
/// Lotes grandes também são limitados pelo orçamento de RAM antes de chegarem a este pool.
pub fn photos_at_once() -> usize {
    crate::resources::cpu_threads()
}

/// As linhas das fotos, as mesmas para o programa inteiro: a importação e as imagens que faltam,
/// ao mesmo tempo, dividem as mesmas linhas. `None` se o sistema não deu as linhas.
fn pool() -> Option<&'static ThreadPool> {
    static POOL: OnceLock<Option<ThreadPool>> = OnceLock::new();
    POOL.get_or_init(|| {
        ThreadPoolBuilder::new()
            .num_threads(photos_at_once())
            .thread_name(|i| format!("lamina-fotos-{i}"))
            .build()
            .ok()
    })
    .as_ref()
}

/// `work` em cada item nas linhas das fotos, com os resultados na ordem da entrada (regra 12 do
/// AGENTS). Sem as linhas, vai um item de cada vez.
pub fn map_photos<T: Send, U: Send>(items: Vec<T>, work: impl Fn(T) -> U + Sync + Send) -> Vec<U> {
    let _gate = image_work_gate()
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    run_in_pool(items, &work)
}

/// Processa imagens ausentes em lotes que respeitam o mesmo orçamento da importação. `too_large`
/// recebe uma foto que não cabe sem decodificá-la; os resultados preservam a ordem da entrada.
pub fn map_photos_bounded<T: Send, U: Send>(
    items: Vec<T>,
    estimate: impl Fn(&T) -> u64 + Sync + Send,
    work: impl Fn(T) -> U + Sync + Send,
    too_large: impl Fn(T) -> U + Sync + Send,
) -> Vec<U> {
    map_photos_bounded_with_budget(items, estimate, work, too_large, crate::resources::current)
}

fn map_photos_bounded_with_budget<T: Send, U: Send>(
    items: Vec<T>,
    estimate: impl Fn(&T) -> u64 + Sync + Send,
    work: impl Fn(T) -> U + Sync + Send,
    too_large: impl Fn(T) -> U + Sync + Send,
    current_budget: impl Fn() -> crate::resources::ResourceBudget,
) -> Vec<U> {
    let count = items.len();
    let mut pending = VecDeque::from(items);
    let mut results = Vec::with_capacity(count);
    while !pending.is_empty() {
        let _gate = image_work_gate()
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let budget = current_budget();
        let mut batch = Vec::new();
        let mut reserved = 0_u64;
        loop {
            let Some(item) = pending.pop_front() else {
                break;
            };
            let weight = estimate(&item).max(1);
            if weight > budget.photo_memory_bytes {
                results.extend(run_in_pool(std::mem::take(&mut batch), &work));
                reserved = 0;
                results.push(too_large(item));
                continue;
            }
            if !batch.is_empty()
                && (batch.len() >= budget.cpu_threads
                    || crate::resources::would_exceed_budget(
                        reserved,
                        weight,
                        budget.photo_memory_bytes,
                    ))
            {
                pending.push_front(item);
                break;
            }
            reserved = reserved.saturating_add(weight);
            batch.push(item);
            if batch.len() >= budget.cpu_threads {
                break;
            }
        }
        results.extend(run_in_pool(batch, &work));
    }
    results
}

fn image_work_gate() -> &'static Mutex<()> {
    static GATE: OnceLock<Mutex<()>> = OnceLock::new();
    GATE.get_or_init(|| Mutex::new(()))
}

fn run_in_pool<T: Send, U: Send>(items: Vec<T>, work: &(impl Fn(T) -> U + Sync + Send)) -> Vec<U> {
    match pool() {
        Some(pool) => pool.install(|| items.into_par_iter().map(work).collect()),
        None => items.into_iter().map(work).collect(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use super::*;
    use crate::resources::ResourceBudget;

    #[test]
    fn lotes_pesados_respeitam_ram_cpu_e_ordem() {
        let items = vec![(1, 6), (2, 6), (3, 2), (4, 11), (5, 4), (6, 4)];
        let done = map_photos_bounded_with_budget(
            items,
            |(_, weight)| *weight,
            |(number, _)| number * 10,
            |(number, _)| number * -10,
            || ResourceBudget::with_limits(2, 10),
        );
        assert_eq!(done, [10, 20, 30, -40, 50, 60]);
    }

    #[test]
    fn tr_b2_pool_respeita_cpu_e_preserva_a_ordem() {
        let (running, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let done = map_photos((0..32).collect(), |i: usize| {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(15));
            running.fetch_sub(1, Ordering::SeqCst);
            i * 10
        });
        // O teto de CPU é compartilhado pelo processo; o número menor por RAM é decidido antes
        // de cada lote. O que vale neste pool é não passar dos núcleos disponíveis.
        let most = most.into_inner();
        assert!(most <= photos_at_once(), "{most} fotos ao mesmo tempo");
        // A ordem da entrada, qualquer que seja a ordem de término.
        assert_eq!(done, (0..32).map(|i| i * 10).collect::<Vec<_>>());
    }

    #[test]
    fn numero_de_trabalhos_usa_os_nucleos_disponiveis() {
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        assert_eq!(photos_at_once(), cores);
    }
}

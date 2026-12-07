//! Orçamento da importação conforme CPU e memória física disponível (spec TR, regra 1).

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, get_current_pid};

pub(crate) const MAX_WORKING_SET_BYTES: u64 = 1_100_000_000;
const UNKNOWN_PROCESS_RESERVE_BYTES: u64 = 200_000_000;
const FALLBACK_PHOTO_MEMORY_BYTES: u64 = 256 * 1024 * 1024;
const MIB: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct MemorySnapshot {
    available_bytes: Option<u64>,
    process_resident_bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResourceBudget {
    pub cpu_threads: usize,
    pub photo_memory_bytes: u64,
}

impl ResourceBudget {
    fn from_snapshot(cpu_threads: usize, memory: MemorySnapshot) -> Self {
        let available_budget = memory
            .available_bytes
            .filter(|available| *available > 0)
            .map_or(FALLBACK_PHOTO_MEMORY_BYTES, |available| available / 2);
        let process_reserve = memory
            .process_resident_bytes
            .unwrap_or(UNKNOWN_PROCESS_RESERVE_BYTES);
        let process_budget = MAX_WORKING_SET_BYTES.saturating_sub(process_reserve);
        let photo_memory_bytes = available_budget.min(process_budget);
        Self {
            cpu_threads: cpu_threads.max(1),
            photo_memory_bytes,
        }
    }
}

impl ResourceBudget {
    #[cfg(test)]
    pub(crate) fn with_limits(cpu_threads: usize, photo_memory_bytes: u64) -> Self {
        Self {
            cpu_threads: cpu_threads.max(1),
            photo_memory_bytes,
        }
    }
}

pub(crate) fn current() -> ResourceBudget {
    ResourceBudget::from_snapshot(cpu_threads(), system_memory_snapshot())
}

pub(crate) fn cpu_threads() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

pub(crate) fn would_exceed_budget(reserved: u64, next: u64, budget: u64) -> bool {
    reserved.saturating_add(next) > budget
}

pub fn estimate_photo_memory(
    file_bytes: u64,
    width: u32,
    height: u32,
    bytes_per_pixel: u64,
) -> u64 {
    let decoded = u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(bytes_per_pixel))
        .unwrap_or(u64::MAX);
    // O decodificador precisa de espaço de trabalho, mas fotos minúsculas não reservam 16 MiB
    // cada. Para fotos grandes, mantemos toda a margem conservadora de 16 MiB.
    let workspace = decoded.clamp(MIB, 16 * MIB);
    decoded
        .saturating_add(file_bytes.saturating_mul(2))
        .saturating_add(workspace)
}

/// Uma amostra comum nos três sistemas: RAM disponível e RSS do próprio Lamina.
fn system_memory_snapshot() -> MemorySnapshot {
    let Ok(mut system) = System::new() else {
        return MemorySnapshot::default();
    };
    system.refresh_memory();
    let available = system.available_memory();
    let available_bytes = (available > 0).then_some(available);
    let process_resident_bytes = get_current_pid().ok().and_then(|pid| {
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            false,
            ProcessRefreshKind::nothing().with_memory(),
        );
        system.process(pid).map(|process| process.memory())
    });
    MemorySnapshot {
        available_bytes,
        process_resident_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tr_b13_orcamento_alcanca_o_teto_sem_passar_dele() {
        let budget = ResourceBudget::from_snapshot(
            12,
            MemorySnapshot {
                available_bytes: Some(8_000_000_000),
                process_resident_bytes: Some(200_000_000),
            },
        );
        assert_eq!(budget.cpu_threads, 12);
        assert_eq!(budget.photo_memory_bytes, 900_000_000);
        assert!(budget.photo_memory_bytes + 200_000_000 <= MAX_WORKING_SET_BYTES);
    }

    #[test]
    fn tr_b14_orcamento_cai_com_pouca_memoria_disponivel() {
        let budget = ResourceBudget::from_snapshot(
            16,
            MemorySnapshot {
                available_bytes: Some(1_000_000_000),
                process_resident_bytes: Some(200_000_000),
            },
        );
        assert_eq!(budget.photo_memory_bytes, 500_000_000);
        assert!(budget.photo_memory_bytes < 900_000_000);
    }

    #[test]
    fn tr_b13_orcamento_desconta_o_working_set_ja_usado_pelo_lamina() {
        let budget = ResourceBudget::from_snapshot(
            12,
            MemorySnapshot {
                available_bytes: Some(8_000_000_000),
                process_resident_bytes: Some(400_000_000),
            },
        );
        assert_eq!(budget.photo_memory_bytes, 700_000_000);
        assert!(budget.photo_memory_bytes + 400_000_000 <= MAX_WORKING_SET_BYTES);
    }

    #[test]
    fn tr_b15_estimativa_cobre_arquivo_e_pixels_sem_estourar() {
        let estimate = estimate_photo_memory(10_000_000, 6000, 4000, 4);
        assert_eq!(estimate, 96_000_000 + 20_000_000 + 16 * MIB);
        assert_eq!(
            estimate_photo_memory(u64::MAX, u32::MAX, u32::MAX, u64::MAX),
            u64::MAX
        );
    }

    #[test]
    fn fotos_pequenas_nao_reservam_dezesseis_mib_cada() {
        let estimate = estimate_photo_memory(2_000, 48, 32, 4);
        assert_eq!(estimate, 6_144 + 4_000 + MIB);
    }

    #[test]
    fn tr_b13_estimativa_jpeg_reduzido_considera_pixels_decodificados() {
        let estimate = estimate_photo_memory(2_000_000, 3000, 2000, 4);
        assert_eq!(estimate, 24_000_000 + 4_000_000 + 16 * MIB);
        assert!(estimate < estimate_photo_memory(2_000_000, 6000, 4000, 4));
    }

    #[test]
    fn memoria_disponivel_indisponivel_usa_orcamento_conservador() {
        let budget = ResourceBudget::from_snapshot(0, MemorySnapshot::default());
        assert_eq!(budget.cpu_threads, 1);
        assert_eq!(budget.photo_memory_bytes, FALLBACK_PHOTO_MEMORY_BYTES);

        let zero = ResourceBudget::from_snapshot(
            4,
            MemorySnapshot {
                available_bytes: Some(0),
                process_resident_bytes: Some(200_000_000),
            },
        );
        assert_eq!(zero.photo_memory_bytes, FALLBACK_PHOTO_MEMORY_BYTES);
    }

    #[test]
    fn tr_b14_lote_com_pouca_memoria_admite_so_o_que_cabe() {
        let budget = 500_000_000;
        let mut reserved = 0;
        let mut count = 0;
        for _ in 0..4 {
            if would_exceed_budget(reserved, 250_000_000, budget) {
                break;
            }
            reserved += 250_000_000;
            count += 1;
        }
        assert_eq!(count, 2);
        assert_eq!(reserved, budget);
    }

    #[test]
    fn tr_b13_lote_de_maquina_forte_pode_passar_de_quatro_fotos() {
        let budget = ResourceBudget::from_snapshot(
            8,
            MemorySnapshot {
                available_bytes: Some(8_000_000_000),
                process_resident_bytes: Some(200_000_000),
            },
        );
        let mut reserved = 0;
        let mut count = 0;
        while count < budget.cpu_threads
            && !would_exceed_budget(reserved, 100_000_000, budget.photo_memory_bytes)
        {
            reserved += 100_000_000;
            count += 1;
        }
        assert_eq!(count, 8);
        assert!(count > 4);
        assert!(reserved <= budget.photo_memory_bytes);
    }
}

//! Tarefas do projeto. Uso: `cargo xtask <tarefa>`.
//!
//! - `verify`: a porta de verificação única (a mesma que o CI roda). Reprova se o cargo-deny
//!   não estiver instalado: sem ele, a checagem de licenças e de avisos de segurança não existe.
//! - `ciclo`: a porta do ciclo de correção (compila, lints e testes; ADR 0018).
//! - `conferir <pasta>`: verify completo, build de release e o exe na pasta (ADR 0018).
//! - `layers`: confere que nenhum crate depende de uma camada igual ou acima dele.
//! - `size`: alerta de tamanho de arquivo (nunca reprova).
//! - `specs`: toda spec implementada tem um teste por cenário BDD.
//! - `asserts`: nenhuma assertiva frouxa (`is_err()` sem conferir o erro) nos testes.
//! - `erros`: nenhum erro chega à janela sem a frase de fotógrafo (spec EH).
//! - `sala-limpa`: nada da marca ou dos arquivos do software de referência no produto.
//! - `cores`, `contraste`, `icones`: o sistema visual da interface (spec DF).
//! - `espelho [--trazer] <pasta>`: copia só o código para o clone do público (`lamina-app`).
//! - `esquema`: grava o JSON Schema do formato do projeto em `docs/formato/` (spec EI).
//! - `portao <termos>`: lista o que foi alocado para a fase que está abrindo.
//! - `fotos <pasta> [quantas] [--lado N]`: fotos sintéticas para os testes de fumaça (da release e
//!   da importação de 1.000 fotos, spec TR).
//! - `exemplo <pasta>`: prepara as fotos do álbum de exemplo (spec PC).
//! - `versao <tag> [--notas <arquivo>]`: a tag da release bate com o `Cargo.toml` e as novidades.
//! - `mcpb <windows|macos> <binário> <pasta>`: a pasta do pacote do Claude Desktop (spec IA).
//! - `limpar [--dias N] [--poupar <pasta>] [--simular]`: apaga o cache incremental (ADR 0015).

mod asserts;
mod conferir;
mod contraste;
mod cores;
mod docs;
mod erros;
mod espelho;
mod esquema;
mod exemplo;
mod exemplo_album;
mod fases;
mod fontes;
mod fotos;
mod icones;
#[cfg(test)]
mod interface;
mod layers;
mod limpar;
mod mcpb;
mod p0;
mod portao;
mod sala_limpa;
mod size;
mod specs;
mod speed;
mod versao;
mod vitrine;

use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let task = std::env::args().nth(1).unwrap_or_default();
    let ok = match task.as_str() {
        "verify" => verify(),
        "ciclo" => ciclo(),
        "conferir" => conferir::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "layers" => layers::run(),
        "size" => {
            size::run();
            true
        }
        "specs" => specs::run(),
        "sala-limpa" => sala_limpa::run(),
        "asserts" => asserts::run(),
        "erros" => erros::run(),
        "docs" => docs::run(),
        "cores" => cores::run(),
        "contraste" => contraste::run(),
        "icones" => icones::run(),
        "esquema" => esquema::run(),
        "espelho" => espelho::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "portao" => portao::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "p0" => p0::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "fotos" => fotos::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "exemplo" => exemplo::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "versao" => versao::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "mcpb" => mcpb::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        "limpar" => limpar::run(&std::env::args().skip(2).collect::<Vec<_>>()),
        _ => {
            eprintln!(
                "uso: cargo xtask <verify | ciclo | conferir | layers | size | specs | asserts | erros | sala-limpa | cores | contraste | icones | esquema | portao | p0 | fotos | exemplo | versao | mcpb | limpar>"
            );
            false
        }
    };
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Uma checagem do repositório: nome e função que diz se passou.
type Check = (&'static str, fn() -> bool);

/// As etapas de cargo das duas portas: o `verify` completo e o `ciclo` de correção.
const CARGO_STEPS: [(&str, &[&str]); 4] = [
    ("formatação", &["fmt", "--all", "--check"]),
    (
        "clippy",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    ),
    // A filmagem (spec FI) só compila com a feature: sem esta linha, o clippy não a veria.
    (
        "clippy da filmagem",
        &[
            "clippy",
            "-p",
            "lamina-app",
            "--features",
            "filmagem",
            "--",
            "-D",
            "warnings",
        ],
    ),
    (
        "testes",
        &["test", "--workspace", "--quiet", "--", "--skip", "rapido"],
    ),
];

/// A porta do ciclo de correção: compila, lints e testes. Sem testes de velocidade —
/// reprovam com a máquina ocupada pelas outras sessões — e sem as checagens de documento,
/// que raramente mudam num bugfix. O `verify` completo roda na entrega (`conferir`) e no
/// lote (regra 8 do AGENTS.md, ADR 0018).
fn ciclo() -> bool {
    for (name, args) in CARGO_STEPS {
        if !step(name, || cargo(args)) {
            return false;
        }
    }
    println!("\n✔ ciclo: verde (o verify completo roda na entrega e no lote)");
    true
}

/// Roda todos os passos em ordem e para no primeiro que reprovar.
fn verify() -> bool {
    // Os testes de velocidade (todos com "rapido" no nome) rodam num passo próprio, um de cada
    // vez: junto dos outros, disputam a máquina e reprovam sem motivo (auditoria do Marco 2, M1).
    for (name, args) in CARGO_STEPS {
        if !step(name, || cargo(args)) {
            return false;
        }
    }
    if !step("testes de velocidade", speed::run) {
        return false;
    }
    let checks: [Check; 9] = [
        ("camadas", layers::run),
        ("specs", specs::run),
        ("assertivas", asserts::run),
        ("erros", erros::run),
        ("sala limpa", sala_limpa::run),
        ("cores", cores::run),
        ("contraste", contraste::run),
        ("ícones e acessibilidade", icones::run),
        ("documentos", docs::run),
    ];
    for (name, check) in checks {
        if !step(name, check) {
            return false;
        }
    }
    size::run();
    if cargo_deny_available() {
        // `advisories` junto das licenças: um aviso de segurança nas dependências reprova a porta
        // aqui também, e não só no CI (auditoria de 2026-11-11, S1).
        let deny = || cargo(&["deny", "check", "advisories", "licenses", "bans", "sources"]);
        if !step("licenças (cargo deny)", deny) {
            return false;
        }
    } else {
        // Sem a ferramenta não há porta: reprovar aqui é melhor do que "verde" sem checagem
        // (auditoria de 2026-11-11, S2).
        eprintln!("\n✘ porta de verificação reprovou em: licenças (cargo deny)");
        eprintln!(
            "  cargo-deny não instalado: instale com `cargo install cargo-deny` e rode de novo."
        );
        return false;
    }
    println!("\n✔ porta de verificação: tudo verde");
    true
}

fn step(name: &str, run: impl FnOnce() -> bool) -> bool {
    let start = std::time::Instant::now();
    println!("\n▶ {name}");
    let ok = run();
    println!("· {name}: {:.1}s", start.elapsed().as_secs_f64());
    if !ok {
        eprintln!("\n✘ porta de verificação reprovou em: {name}");
    }
    ok
}

fn cargo(args: &[&str]) -> bool {
    Command::new(env!("CARGO"))
        .args(args)
        .status()
        .is_ok_and(|status| status.success())
}

fn cargo_deny_available() -> bool {
    Command::new(env!("CARGO"))
        .args(["deny", "--version"])
        .output()
        .is_ok_and(|out| out.status.success())
}

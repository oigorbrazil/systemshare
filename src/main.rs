//! Linha de comando do System Share.
//!
//!   systemshare servir   <pasta> --chave <senha> [--porta 47800]
//!   systemshare conectar <pasta> <host:porta> --chave <senha> [--intervalo 60]
//!   systemshare status   <pasta>

use anyhow::{Context, Result, bail};
use systemshare::engine::{self, Config, Estado, Evento, Papel};
use systemshare::index::Index;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

struct Args {
    positional: Vec<String>,
    chave: Option<String>,
    porta: u16,
    intervalo: u64,
}

fn parse_args() -> Result<Args> {
    let mut args = Args { positional: vec![], chave: None, porta: engine::PORTA_PADRAO, intervalo: 60 };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--chave" => args.chave = Some(it.next().context("--chave precisa de um valor")?),
            "--porta" => args.porta = it.next().context("--porta precisa de um valor")?.parse()?,
            "--intervalo" => args.intervalo = it.next().context("--intervalo precisa de um valor")?.parse()?,
            _ if a.starts_with("--") => bail!("opção desconhecida: {a}"),
            _ => args.positional.push(a),
        }
    }
    Ok(args)
}

fn folder(arg: Option<&String>) -> Result<PathBuf> {
    let p = PathBuf::from(arg.context("informe a pasta")?);
    std::fs::create_dir_all(&p)?;
    let full = p.canonicalize()?;
    // No Windows, canonicalize devolve `\\?\C:\...`; o caminho normal é mais legível.
    Ok(match full.to_str().and_then(|s| s.strip_prefix(r"\\?\")) {
        Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => full,
    })
}

/// Imprime os eventos do motor; repete o estado só quando ele muda.
fn printer() -> engine::Emit {
    let last = Mutex::new(None::<(Estado, String)>);
    Arc::new(move |ev| match ev {
        Evento::Log { texto } => println!("  {texto}"),
        Evento::Rodada { stats: s } if !engine::stats_vazio(&s) => println!(
            "recebidos {} ({} pela rede, {} reaproveitado), enviados {} ({}), apagados {}, conflitos {}, adiados {}",
            s.received,
            engine::human(s.bytes_received),
            engine::human(s.bytes_reused),
            s.sent,
            engine::human(s.bytes_sent),
            s.deleted,
            s.conflicts,
            s.skipped
        ),
        Evento::Rodada { .. } | Evento::Par { .. } => {}
        Evento::Estado { estado, detalhe } => {
            let mut last = last.lock().unwrap();
            if last.as_ref() != Some(&(estado, detalhe.clone())) {
                println!("[{estado:?}] {detalhe}");
                *last = Some((estado, detalhe));
            }
        }
    })
}

fn run(cfg: Config) -> Result<()> {
    println!("System Share: pasta {}", cfg.pasta.display());
    let _handle = engine::iniciar(cfg, printer())?;
    loop {
        std::thread::park();
    }
}

fn main() -> Result<()> {
    let args = parse_args()?;
    let chave = || args.chave.clone().context("informe --chave (a mesma senha nos dois PCs)");
    match args.positional.first().map(String::as_str) {
        Some("servir") => run(Config {
            pasta: folder(args.positional.get(1))?,
            chave: chave()?,
            papel: Papel::Servidor { porta: args.porta },
        }),
        Some("conectar") => run(Config {
            pasta: folder(args.positional.get(1))?,
            chave: chave()?,
            papel: Papel::Cliente {
                endereco: args.positional.get(2).context("informe host:porta do outro PC")?.clone(),
                intervalo: args.intervalo,
            },
        }),
        Some("status") => {
            let root = folder(args.positional.get(1))?;
            let mut idx = Index::load(&root)?;
            let changed = idx.scan(&root)?;
            idx.save(&root)?;
            let vivos = idx.files.values().filter(|e| !e.deleted).count();
            let blocos: usize = idx.files.values().map(|e| e.blocks.len()).sum();
            println!("dispositivo: {}", idx.device);
            println!("arquivos: {vivos} em {blocos} pedaços (+{} exclusões registradas)", idx.files.len() - vivos);
            println!("mudanças desde a última rodada: {changed}");
            Ok(())
        }
        _ => {
            eprintln!(
                "uso:\n  systemshare servir   <pasta> --chave <senha> [--porta {}]\n  \
                 systemshare conectar <pasta> <host:porta> --chave <senha> [--intervalo 60]\n  \
                 systemshare status   <pasta>",
                engine::PORTA_PADRAO
            );
            std::process::exit(2);
        }
    }
}

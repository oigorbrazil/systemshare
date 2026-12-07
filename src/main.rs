//! Espelho: mantém uma pasta igual em dois PCs (Windows, macOS ou Linux).
//!
//!   espelho servir   <pasta> --chave <senha> [--porta 47800]
//!   espelho conectar <pasta> <host:porta> --chave <senha> [--intervalo 10]
//!   espelho status   <pasta>

mod index;
mod protocol;
mod secure;
mod sync;

use anyhow::{Context, Result, bail};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

const PORTA_PADRAO: u16 = 47800;

struct Args {
    positional: Vec<String>,
    chave: Option<String>,
    porta: u16,
    intervalo: u64,
}

fn parse_args() -> Result<Args> {
    let mut args = Args { positional: vec![], chave: None, porta: PORTA_PADRAO, intervalo: 10 };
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

fn key(args: &Args) -> Result<[u8; 32]> {
    let secret = args.chave.as_deref().context("informe --chave (a mesma senha nos dois PCs)")?;
    if secret.len() < 8 {
        bail!("use uma chave com pelo menos 8 caracteres");
    }
    secure::derive_psk(secret)
}

fn report(peer: &str, stats: &sync::Stats) {
    let sync::Stats { received, sent, deleted, conflicts, skipped } = stats;
    if received + sent + deleted + conflicts + skipped > 0 {
        println!(
            "[{peer}] recebidos {received}, enviados {sent}, apagados {deleted}, conflitos {conflicts}, adiados {skipped}"
        );
    }
}

fn serve(root: &Path, key: [u8; 32], port: u16) -> Result<()> {
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    println!("Espelho servindo {} na porta {port}", root.display());
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(s) => s,
            Err(err) => {
                eprintln!("conexão falhou: {err}");
                continue;
            }
        };
        let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_default();
        match sync::session(stream, root, &key, false) {
            Ok(stats) => report(&peer, &stats),
            Err(err) => eprintln!("[{peer}] rodada falhou: {err:#}"),
        }
    }
    Ok(())
}

fn connect(root: &Path, key: [u8; 32], addr: &str, interval: u64) -> Result<()> {
    println!("Espelho sincronizando {} com {addr} a cada {interval}s", root.display());
    loop {
        match TcpStream::connect(addr) {
            Ok(stream) => match sync::session(stream, root, &key, true) {
                Ok(stats) => report(addr, &stats),
                Err(err) => eprintln!("rodada falhou: {err:#}"),
            },
            Err(err) => eprintln!("não consegui conectar em {addr}: {err}"),
        }
        std::thread::sleep(Duration::from_secs(interval));
    }
}

fn status(root: &Path) -> Result<()> {
    let mut idx = index::Index::load(root)?;
    let changed = idx.scan(root)?;
    idx.save(root)?;
    let vivos = idx.files.values().filter(|e| !e.deleted).count();
    println!("dispositivo: {}", idx.device);
    println!("arquivos: {vivos} (+{} exclusões registradas)", idx.files.len() - vivos);
    println!("mudanças desde a última rodada: {changed}");
    Ok(())
}

fn main() -> Result<()> {
    let args = parse_args()?;
    match args.positional.first().map(String::as_str) {
        Some("servir") => serve(&folder(args.positional.get(1))?, key(&args)?, args.porta),
        Some("conectar") => {
            let root = folder(args.positional.get(1))?;
            let addr = args.positional.get(2).context("informe host:porta do outro PC")?;
            connect(&root, key(&args)?, addr, args.intervalo)
        }
        Some("status") => status(&folder(args.positional.get(1))?),
        _ => {
            eprintln!(
                "uso:\n  espelho servir   <pasta> --chave <senha> [--porta {PORTA_PADRAO}]\n  \
                 espelho conectar <pasta> <host:porta> --chave <senha> [--intervalo 10]\n  \
                 espelho status   <pasta>"
            );
            std::process::exit(2);
        }
    }
}

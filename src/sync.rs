//! Decide o que fazer com cada arquivo e executa uma rodada de sincronização.

use crate::index::{
    self, Entry, Index, META_DIR, VvOrder, compare, invalid_on_windows, merge, mtime_ms, now_ms,
    safe_join,
};
use crate::protocol::{self, Msg};
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// Baixar a versão remota. `conflict`: antes, guardar a cópia local com outro nome.
    Download { conflict: bool },
    /// Apagar o arquivo local (vai para a lixeira do Espelho).
    Delete,
    /// Conteúdo já igual: só atualizar o vetor de versão.
    Adopt,
}

#[derive(Debug, Clone)]
pub struct Planned {
    pub action: Action,
    pub local: Option<Entry>,
    pub remote: Entry,
}

/// Compara o índice local com o remoto. É determinístico: os dois lados chegam
/// à mesma conclusão sobre quem vence cada conflito, então nunca disputam o arquivo.
pub fn plan(
    local: &Index,
    remote: &BTreeMap<String, Entry>,
    remote_device: &str,
) -> BTreeMap<String, Planned> {
    let mut out = BTreeMap::new();
    for (rel, r) in remote {
        let l = local.files.get(rel);
        let action = match l {
            None if r.deleted => Some(Action::Adopt),
            None => Some(Action::Download { conflict: false }),
            Some(l) => match compare(&l.vv, &r.vv) {
                VvOrder::Equal | VvOrder::Greater => None,
                VvOrder::Less => match (l.deleted, r.deleted) {
                    (true, true) => Some(Action::Adopt),
                    (false, true) => Some(Action::Delete),
                    (false, false) if l.hash == r.hash => Some(Action::Adopt),
                    _ => Some(Action::Download { conflict: false }),
                },
                VvOrder::Concurrent => match (l.deleted, r.deleted) {
                    (true, true) => Some(Action::Adopt),
                    // Edição vence exclusão.
                    (true, false) => Some(Action::Download { conflict: false }),
                    (false, true) => None,
                    (false, false) if l.hash == r.hash => Some(Action::Adopt),
                    (false, false) => {
                        // Os dois editaram: vence o mais recente; empate, o maior ID.
                        let remote_wins = (r.mtime, remote_device) > (l.mtime, local.device.as_str());
                        remote_wins.then_some(Action::Download { conflict: true })
                    }
                },
            },
        };
        if let Some(action) = action {
            out.insert(rel.clone(), Planned { action, local: l.cloned(), remote: r.clone() });
        }
    }
    out
}

#[derive(Debug, Default)]
pub struct Stats {
    pub received: usize,
    pub sent: usize,
    pub deleted: usize,
    pub conflicts: usize,
    pub skipped: usize,
}

/// O disco ainda está como o índice diz? Se não, alguém mexeu durante a rodada:
/// não tocamos no arquivo agora, e a próxima rodada resolve.
fn still_matches(path: &Path, local: Option<&Entry>) -> bool {
    match local {
        None => !path.exists(),
        Some(e) if e.deleted => !path.exists(),
        Some(e) => fs::metadata(path).map(|m| m.len() == e.size && mtime_ms(&m) == e.mtime).unwrap_or(false),
    }
}

fn trash(root: &Path, rel: &str, path: &Path) -> Result<()> {
    let mut dest = root.join(META_DIR).join("lixeira").join(now_ms().to_string());
    for part in rel.split('/') {
        dest.push(part);
    }
    fs::create_dir_all(dest.parent().unwrap())?;
    fs::rename(path, &dest)?;
    Ok(())
}

/// Remove pastas que ficaram vazias depois de uma exclusão, sem passar da raiz.
fn prune_empty_parents(root: &Path, path: &Path) {
    let mut dir = path.parent();
    while let Some(d) = dir {
        if d == root || fs::remove_dir(d).is_err() {
            break;
        }
        dir = d.parent();
    }
}

/// `relatorio.docx` -> `relatorio (conflito a1b2c3d4 2026-12-06 14h30).docx`
fn conflict_path(path: &Path, device: &str) -> PathBuf {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let secs = (now_ms() / 1000) as i64;
    let (y, m, d) = civil_from_days(secs.div_euclid(86_400));
    let tod = secs.rem_euclid(86_400);
    let name = format!(
        "{stem} (conflito {} {y:04}-{m:02}-{d:02} {:02}h{:02}){ext}",
        &device[..device.len().min(8)],
        tod / 3600,
        tod % 3600 / 60
    );
    path.with_file_name(name)
}

/// Dias desde 1970-01-01 -> (ano, mês, dia), em UTC.
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

struct Conn {
    r: BufReader<TcpStream>,
    w: BufWriter<TcpStream>,
    initiator: bool,
}

impl Conn {
    /// Troca uma mensagem em ordem fixa (quem conectou fala primeiro), sem deadlock.
    fn exchange(&mut self, msg: &Msg) -> Result<Msg> {
        if self.initiator {
            protocol::send(&mut self.w, msg)?;
            self.w.flush()?;
            protocol::recv(&mut self.r)
        } else {
            let theirs = protocol::recv(&mut self.r)?;
            protocol::send(&mut self.w, msg)?;
            self.w.flush()?;
            Ok(theirs)
        }
    }
}

fn authenticate(conn: &mut Conn, key: &[u8; 32], device: &str) -> Result<String> {
    let my_nonce = index::random_nonce();
    let Msg::Hello { device: their_device, nonce: their_nonce } =
        conn.exchange(&Msg::Hello { device: device.to_string(), nonce: my_nonce.clone() })?
    else {
        bail!("esperava Hello");
    };
    if their_device == device {
        bail!("o outro lado tem o mesmo ID de dispositivo (pasta copiada com .espelho?)");
    }
    let mine = protocol::proof(key, &their_nonce, device);
    let Msg::Proof { mac } = conn.exchange(&Msg::Proof { mac: mine })? else {
        bail!("esperava Proof");
    };
    let expected = blake3::Hash::from_hex(protocol::proof(key, &my_nonce, &their_device))?;
    // Comparação de blake3::Hash é em tempo constante.
    if blake3::Hash::from_hex(&mac).ok() != Some(expected) {
        bail!("senha de pareamento diferente");
    }
    Ok(their_device)
}

fn send_files(conn: &mut Conn, root: &Path, idx: &Index, wanted: &[String], stats: &mut Stats) -> Result<()> {
    for rel in wanted {
        let entry = idx.files.get(rel).filter(|e| !e.deleted);
        let file = entry.and_then(|e| {
            let path = safe_join(root, rel)?;
            let f = fs::File::open(path).ok()?;
            (f.metadata().ok()?.len() == e.size).then_some((f, e.size))
        });
        let Some((file, size)) = file else {
            protocol::send(&mut conn.w, &Msg::FileMissing { path: rel.clone() })?;
            continue;
        };
        protocol::send(&mut conn.w, &Msg::File { path: rel.clone(), size })?;
        let copied = io::copy(&mut file.take(size), &mut conn.w)?;
        if copied < size {
            // O arquivo encolheu no meio do envio: completa com zeros para manter o
            // quadro; o hash não vai bater e o outro lado descarta.
            io::copy(&mut io::repeat(0).take(size - copied), &mut conn.w)?;
        }
        stats.sent += 1;
    }
    protocol::send(&mut conn.w, &Msg::Done)?;
    conn.w.flush()?;
    Ok(())
}

fn recv_files(
    conn: &mut Conn,
    root: &Path,
    idx: &mut Index,
    planned: &BTreeMap<String, Planned>,
    stats: &mut Stats,
) -> Result<()> {
    let tmp_dir = root.join(META_DIR).join("tmp");
    fs::create_dir_all(&tmp_dir)?;
    loop {
        let (rel, size) = match protocol::recv(&mut conn.r)? {
            Msg::Done => return Ok(()),
            Msg::FileMissing { path } => {
                println!("  ~ {path}: mudou no outro PC durante a rodada, fica para a próxima");
                stats.skipped += 1;
                continue;
            }
            Msg::File { path, size } => (path, size),
            other => bail!("mensagem inesperada: {other:?}"),
        };
        let tmp = tmp_dir.join(format!("{}.part", index::random_nonce()));
        let mut hasher = blake3::Hasher::new();
        {
            let mut out = BufWriter::new(fs::File::create(&tmp)?);
            let mut limited = (&mut conn.r).take(size);
            let mut buf = vec![0u8; 256 * 1024];
            loop {
                let n = limited.read(&mut buf)?;
                if n == 0 {
                    break;
                }
                hasher.update(&buf[..n]);
                out.write_all(&buf[..n])?;
            }
            out.flush()?;
        }
        if let Err(err) = place_file(root, idx, planned, &rel, size, &tmp, hasher.finalize(), stats) {
            println!("  ! {rel}: {err:#}");
            stats.skipped += 1;
        }
        let _ = fs::remove_file(&tmp);
    }
}

#[allow(clippy::too_many_arguments)]
fn place_file(
    root: &Path,
    idx: &mut Index,
    planned: &BTreeMap<String, Planned>,
    rel: &str,
    size: u64,
    tmp: &Path,
    hash: blake3::Hash,
    stats: &mut Stats,
) -> Result<()> {
    let Some(p) = planned.get(rel) else { bail!("arquivo não pedido, descartado") };
    let Action::Download { conflict } = p.action else { bail!("arquivo não pedido, descartado") };
    if size != p.remote.size || hash.to_hex().as_str() != p.remote.hash {
        bail!("mudou no outro PC durante o envio, fica para a próxima");
    }
    let path = safe_join(root, rel).context("caminho inválido")?;
    if !still_matches(&path, p.local.as_ref()) {
        bail!("mudou aqui durante a rodada, fica para a próxima");
    }
    if path.exists() {
        if conflict {
            let copy = conflict_path(&path, &idx.device);
            fs::rename(&path, &copy)?;
            let name = copy.file_name().unwrap_or_default().to_string_lossy();
            println!("  ! conflito em {rel}: a versão deste PC foi guardada como \"{name}\"");
            stats.conflicts += 1;
        } else {
            trash(root, rel, &path)?;
        }
    }
    let mtime = UNIX_EPOCH + Duration::from_millis(p.remote.mtime);
    fs::OpenOptions::new().write(true).open(tmp)?.set_modified(mtime)?;
    fs::create_dir_all(path.parent().unwrap())?;
    fs::rename(tmp, &path)?;
    let actual_mtime = mtime_ms(&fs::metadata(&path)?);
    let vv = match &p.local {
        Some(l) => merge(&l.vv, &p.remote.vv),
        None => p.remote.vv.clone(),
    };
    idx.files.insert(
        rel.to_string(),
        Entry { size, mtime: actual_mtime, hash: p.remote.hash.clone(), deleted: false, vv },
    );
    println!("  ↓ {rel}");
    stats.received += 1;
    Ok(())
}

/// Aplica o que não precisa de transferência: exclusões e ajustes de versão.
fn apply_local(root: &Path, idx: &mut Index, planned: &BTreeMap<String, Planned>, stats: &mut Stats) {
    for (rel, p) in planned {
        let vv = match &p.local {
            Some(l) => merge(&l.vv, &p.remote.vv),
            None => p.remote.vv.clone(),
        };
        match p.action {
            Action::Adopt => {
                let base = p.local.clone().unwrap_or_else(|| p.remote.clone());
                idx.files.insert(rel.clone(), Entry { vv, ..base });
            }
            Action::Delete => {
                let Some(path) = safe_join(root, rel) else { continue };
                if !still_matches(&path, p.local.as_ref()) {
                    stats.skipped += 1;
                    continue;
                }
                if let Err(err) = trash(root, rel, &path) {
                    println!("  ! {rel}: não consegui apagar: {err}");
                    stats.skipped += 1;
                    continue;
                }
                prune_empty_parents(root, &path);
                idx.files.insert(rel.clone(), Entry { vv, ..p.remote.clone() });
                println!("  ✕ {rel}");
                stats.deleted += 1;
            }
            Action::Download { .. } => {}
        }
    }
}

/// Uma rodada completa: autentica, escaneia, troca índices, transfere e grava.
pub fn session(stream: TcpStream, root: &Path, key: &[u8; 32], initiator: bool) -> Result<Stats> {
    stream.set_read_timeout(Some(Duration::from_secs(120)))?;
    stream.set_write_timeout(Some(Duration::from_secs(120)))?;
    stream.set_nodelay(true)?;
    let mut conn = Conn { r: BufReader::new(stream.try_clone()?), w: BufWriter::new(stream), initiator };

    let mut idx = Index::load(root)?;
    let their_device = authenticate(&mut conn, key, &idx.device)?;
    let changed = idx.scan(root)?;
    if changed > 0 {
        println!("  {changed} mudança(s) local(is) detectada(s)");
    }
    idx.save(root)?;

    let Msg::Index { files: remote } = conn.exchange(&Msg::Index { files: idx.files.clone() })? else {
        bail!("esperava Index");
    };
    let planned = plan(&idx, &remote, &their_device);
    let mut stats = Stats::default();
    apply_local(root, &mut idx, &planned, &mut stats);
    idx.save(root)?;

    let wants: Vec<String> = planned
        .iter()
        .filter(|(_, p)| matches!(p.action, Action::Download { .. }))
        .filter(|(rel, _)| {
            let ok = safe_join(root, rel).is_some() && !(cfg!(windows) && invalid_on_windows(rel));
            if !ok {
                println!("  ! {rel}: nome não permitido neste sistema, ignorado");
            }
            ok
        })
        .map(|(rel, _)| rel.clone())
        .collect();
    let Msg::Want { paths: their_wants } = conn.exchange(&Msg::Want { paths: wants })? else {
        bail!("esperava Want");
    };

    if initiator {
        send_files(&mut conn, root, &idx, &their_wants, &mut stats)?;
        recv_files(&mut conn, root, &mut idx, &planned, &mut stats)?;
    } else {
        recv_files(&mut conn, root, &mut idx, &planned, &mut stats)?;
        send_files(&mut conn, root, &idx, &their_wants, &mut stats)?;
    }
    idx.save(root)?;
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::VersionVector;

    fn entry(hash: &str, mtime: u64, vv: &[(&str, u64)]) -> Entry {
        let vv: VersionVector = vv.iter().map(|(k, v)| (k.to_string(), *v)).collect();
        Entry { size: 1, mtime, hash: hash.into(), deleted: hash.is_empty(), vv }
    }

    fn local(files: &[(&str, Entry)]) -> Index {
        Index { device: "a".into(), files: files.iter().map(|(k, e)| (k.to_string(), e.clone())).collect() }
    }

    fn remote(files: &[(&str, Entry)]) -> BTreeMap<String, Entry> {
        files.iter().map(|(k, e)| (k.to_string(), e.clone())).collect()
    }

    #[test]
    fn baixa_arquivo_novo_e_versao_mais_nova() {
        let l = local(&[("x", entry("h1", 1, &[("a", 1)]))]);
        let r = remote(&[("x", entry("h2", 2, &[("a", 1), ("b", 1)])), ("y", entry("h3", 1, &[("b", 1)]))]);
        let p = plan(&l, &r, "b");
        assert_eq!(p["x"].action, Action::Download { conflict: false });
        assert_eq!(p["y"].action, Action::Download { conflict: false });
    }

    #[test]
    fn propaga_exclusao() {
        let l = local(&[("x", entry("h1", 1, &[("a", 1)]))]);
        let r = remote(&[("x", entry("", 2, &[("a", 1), ("b", 1)]))]);
        assert_eq!(plan(&l, &r, "b")["x"].action, Action::Delete);
    }

    #[test]
    fn edicao_vence_exclusao_concorrente() {
        let l = local(&[("x", entry("h2", 5, &[("a", 2)]))]);
        let r = remote(&[("x", entry("", 9, &[("a", 1), ("b", 1)]))]);
        assert!(plan(&l, &r, "b").is_empty(), "local editado vence; o outro lado baixa");
        let l2 = local(&[("x", entry("", 9, &[("a", 2)]))]);
        let r2 = remote(&[("x", entry("h2", 5, &[("a", 1), ("b", 1)]))]);
        assert_eq!(plan(&l2, &r2, "b")["x"].action, Action::Download { conflict: false });
    }

    #[test]
    fn conflito_e_decidido_igual_dos_dois_lados() {
        let ea = entry("ha", 10, &[("a", 2)]);
        let eb = entry("hb", 20, &[("a", 1), ("b", 1)]);
        let lado_a = plan(&local(&[("x", ea.clone())]), &remote(&[("x", eb.clone())]), "b");
        let mut idx_b = local(&[("x", eb)]);
        idx_b.device = "b".into();
        let lado_b = plan(&idx_b, &remote(&[("x", ea)]), "a");
        assert_eq!(lado_a["x"].action, Action::Download { conflict: true });
        assert!(lado_b.is_empty(), "b venceu e não faz nada");
    }

    #[test]
    fn mesmo_conteudo_so_ajusta_versao() {
        let l = local(&[("x", entry("h", 1, &[("a", 1)]))]);
        let r = remote(&[("x", entry("h", 2, &[("b", 1)]))]);
        assert_eq!(plan(&l, &r, "b")["x"].action, Action::Adopt);
    }

    #[test]
    fn data_civil() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_428), (2025, 12, 6));
    }
}

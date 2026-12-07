//! Verificação de atualizações pela página de versões (releases) do projeto no GitHub.
//!
//! Só consulta e avisa: baixar e instalar fica com a pessoa, pela página da versão.
//! A requisição não leva nada além do número da versão instalada no User-Agent.

use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const REPOSITORIO: &str = "oigorbrazil/systemshare";
pub const VERSAO_ATUAL: &str = env!("CARGO_PKG_VERSION");

/// Resultado da última verificação, guardado no app e enviado à janela.
#[derive(Debug, Clone, Serialize, Default)]
pub struct Atualizacao {
    pub atual: String,
    /// Versão mais nova publicada (sem o "v"), se a consulta deu certo e há alguma.
    pub ultima: Option<String>,
    pub disponivel: bool,
    /// Página da versão nova no GitHub.
    pub url: Option<String>,
    pub verificado_em: Option<u64>,
    pub erro: Option<String>,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// "v1.2.3", "1.2", "1.2.3-beta" → (1, 2, 3). Pré-lançamentos contam pela parte numérica.
pub fn versao(texto: &str) -> Option<(u64, u64, u64)> {
    let t = texto.trim().trim_start_matches(['v', 'V']);
    let nucleo = t.split(['-', '+']).next()?;
    let mut partes = nucleo.split('.').map(|p| p.parse::<u64>());
    let maior = partes.next()?.ok()?;
    let menor = partes.next().unwrap_or(Ok(0)).ok()?;
    let patch = partes.next().unwrap_or(Ok(0)).ok()?;
    Some((maior, menor, patch))
}

pub fn mais_nova(candidata: &str, atual: &str) -> bool {
    matches!((versao(candidata), versao(atual)), (Some(c), Some(a)) if c > a)
}

/// Só abrimos no navegador páginas do próprio repositório.
pub fn url_confiavel(url: &str) -> bool {
    url.starts_with(&format!("https://github.com/{REPOSITORIO}/"))
}

/// Consulta a versão mais recente (bloqueia; chame fora da thread da interface).
pub fn verificar(agora_ms: u64) -> Atualizacao {
    let mut r = Atualizacao { atual: VERSAO_ATUAL.into(), verificado_em: Some(agora_ms), ..Default::default() };
    match buscar() {
        Ok(Some(rel)) => {
            let ultima = rel.tag_name.trim_start_matches(['v', 'V']).to_string();
            r.disponivel = mais_nova(&ultima, VERSAO_ATUAL);
            r.url = url_confiavel(&rel.html_url).then_some(rel.html_url);
            r.ultima = Some(ultima);
        }
        Ok(None) => {} // nenhuma versão publicada ainda
        Err(e) => r.erro = Some(e),
    }
    r
}

fn buscar() -> Result<Option<Release>, String> {
    let agente = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).build().new_agent();
    let url = format!("https://api.github.com/repos/{REPOSITORIO}/releases/latest");
    let resposta = agente
        .get(&url)
        .header("User-Agent", &format!("SystemShare/{VERSAO_ATUAL}"))
        .header("Accept", "application/vnd.github+json")
        .call();
    match resposta {
        Ok(mut resp) => {
            let rel: Release = resp.body_mut().read_json().map_err(|e| format!("resposta inválida: {e}"))?;
            Ok((!rel.draft && !rel.prerelease).then_some(rel))
        }
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Err(ureq::Error::StatusCode(c)) => Err(format!("o GitHub respondeu {c}")),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn compara_versoes() {
        assert_eq!(versao("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(versao("0.2"), Some((0, 2, 0)));
        assert_eq!(versao("1.0.0-beta.1"), Some((1, 0, 0)));
        assert_eq!(versao("abc"), None);
        assert!(mais_nova("v0.2.0", "0.1.0"));
        assert!(mais_nova("0.10.0", "0.9.9"));
        assert!(!mais_nova("0.1.0", "0.1.0"));
        assert!(!mais_nova("0.0.9", "0.1.0"));
        assert!(!mais_nova("lixo", "0.1.0"));
    }

    #[test]
    fn so_abre_paginas_do_repositorio() {
        assert!(url_confiavel("https://github.com/oigorbrazil/systemshare/releases/tag/v0.2.0"));
        assert!(!url_confiavel("https://github.com/outro/systemshare/releases"));
        assert!(!url_confiavel("https://github.com/oigorbrazil/systemshare-falso/releases"));
        assert!(!url_confiavel("http://github.com/oigorbrazil/systemshare/releases"));
    }

    /// Consulta o GitHub de verdade: `cargo test -p systemshare-app -- --ignored`.
    #[test]
    #[ignore]
    fn consulta_o_github() {
        let r = verificar(0);
        assert!(r.erro.is_none(), "{:?}", r.erro);
        println!("{r:?}");
    }
}

"use strict";

/* ---------- Textos (pt-BR / en) ---------- */

const TEXTOS = {
  pt: {
    estePc: "Este PC", outroPc: "Outro PC", pasta: "Pasta", abrir: "Abrir", ultimaSync: "Última sincronização",
    atividade: "Atividade", logVazio: "Quando arquivos forem recebidos, apagados ou entrarem em conflito, eles aparecem aqui.",
    configuracao: "Configuração", pastaSincronizada: "Pasta sincronizada", nenhumaPasta: "Nenhuma pasta escolhida",
    escolher: "Escolher…", papel: "Como este PC se conecta", papelServidor: "Espera o outro PC", papelCliente: "Conecta no outro PC",
    ajudaServidor: "Escolha esta opção em um dos dois PCs. Ele fica esperando, e o outro conecta nele.",
    ajudaCliente: "Escolha esta opção no outro PC e digite o endereço que aparece no primeiro.",
    enderecoLocal: "Endereço deste PC", copiar: "Copiar", copiado: "Copiado",
    ajudaEnderecoLocal: "Digite esse endereço no outro PC, na opção “Conecta no outro PC”.",
    enderecoOutro: "Endereço do outro PC", ajudaEndereco: "Aparece no outro PC, em “Endereço deste PC”.",
    senha: "Senha de pareamento", mostrar: "Mostrar", ocultar: "Ocultar", gerar: "Gerar",
    ajudaSenha: "Use a mesma senha nos dois PCs. Ela nunca sai do computador; quanto mais longa, mais segura.",
    parar: "Parar", comecar: "Começar a sincronizar", aplicar: "Salvar e reiniciar", iniciando: "Iniciando…",
    st_sincronizado: "Sincronizado", st_sincronizando: "Sincronizando", st_aguardando: "Aguardando", st_sem_conexao: "Sem conexão", st_parado: "Parado",
    dt_parado: "Escolha a pasta, como este PC se conecta e a senha, e clique em “Começar a sincronizar”.",
    dt_parado_cfg: "A sincronização está parada.",
    dt_aguardando: (end) => `Aguardando o outro PC. Nele, use o endereço <strong>${end}</strong>.`,
    dt_conectado: (end) => `As duas pastas estão iguais. Conectado a <strong>${end}</strong>.`,
    dt_conectando: (end) => `Conectando a <strong>${end}</strong>…`,
    dt_sincronizando: "Comparando as duas pastas…",
    err_senha: "O outro PC recusou a conexão. Confira se a senha é a mesma nos dois.",
    err_recusada: "O outro PC não está aceitando conexões. Ele está ligado, com o System Share aberto em “Espera o outro PC”?",
    err_tempo: "Sem resposta desse endereço. Confira o endereço e se os dois PCs estão na mesma rede.",
    err_porta: "Outro programa já usa a porta do System Share. Feche-o ou reinicie o computador.",
    err_generico: "Não foi possível sincronizar:",
    nunca: "Ainda não", agora: "agora", aindaNao: "Ainda não conectado",
    v_pasta: "Escolha a pasta que vai ficar igual nos dois PCs.",
    v_endereco: "Digite o endereço do outro PC.",
    v_chave: "Use pelo menos 8 caracteres.",
    l_recebido: "Recebido", l_reaproveitado: (p) => `${p}% já estava aqui`, l_removido: "Movido para a lixeira do System Share",
    l_conflito: (c) => `Os dois PCs mudaram. A versão deste PC foi guardada como “${c}”.`,
    l_adiado: "Mudou durante a sincronização; vai na próxima.",
    l_locais: (n) => n === 1 ? "1 alteração encontrada neste PC" : `${n} alterações encontradas neste PC`,
    sistema: { Windows: "Windows", macOS: "macOS", Linux: "Linux" },
    versao: (v) => `System Share ${v}`, verificarAtualizacao: "Verificar atualizações", verificando: "Verificando…",
    verNovidades: "Ver novidades e baixar",
    up_disponivel: (v) => `A versão ${v} do System Share está disponível.`,
    up_em_dia: "Você está usando a versão mais recente.",
    up_nenhuma: "Ainda não há versões publicadas.",
    up_erro: "Não foi possível verificar agora. Confira a conexão com a internet.",
  },
  en: {
    estePc: "This PC", outroPc: "Other PC", pasta: "Folder", abrir: "Open", ultimaSync: "Last sync",
    atividade: "Activity", logVazio: "Files that are received, deleted or in conflict show up here.",
    configuracao: "Settings", pastaSincronizada: "Synced folder", nenhumaPasta: "No folder chosen",
    escolher: "Choose…", papel: "How this PC connects", papelServidor: "Waits for the other PC", papelCliente: "Connects to the other PC",
    ajudaServidor: "Pick this on one of the two PCs. It waits, and the other one connects to it.",
    ajudaCliente: "Pick this on the other PC and type the address shown on the first one.",
    enderecoLocal: "This PC’s address", copiar: "Copy", copiado: "Copied",
    ajudaEnderecoLocal: "Type this address on the other PC, under “Connects to the other PC”.",
    enderecoOutro: "Other PC’s address", ajudaEndereco: "Shown on the other PC, under “This PC’s address”.",
    senha: "Pairing password", mostrar: "Show", ocultar: "Hide", gerar: "Generate",
    ajudaSenha: "Use the same password on both PCs. It never leaves the computer; longer is safer.",
    parar: "Stop", comecar: "Start syncing", aplicar: "Save and restart", iniciando: "Starting…",
    st_sincronizado: "In sync", st_sincronizando: "Syncing", st_aguardando: "Waiting", st_sem_conexao: "No connection", st_parado: "Stopped",
    dt_parado: "Choose the folder, how this PC connects and the password, then click “Start syncing”.",
    dt_parado_cfg: "Syncing is stopped.",
    dt_aguardando: (end) => `Waiting for the other PC. On it, use the address <strong>${end}</strong>.`,
    dt_conectado: (end) => `Both folders match. Connected to <strong>${end}</strong>.`,
    dt_conectando: (end) => `Connecting to <strong>${end}</strong>…`,
    dt_sincronizando: "Comparing both folders…",
    err_senha: "The other PC refused the connection. Check that the password is the same on both.",
    err_recusada: "The other PC isn’t accepting connections. Is it on, with System Share open on “Waits for the other PC”?",
    err_tempo: "No answer from that address. Check the address and that both PCs are on the same network.",
    err_porta: "Another program is already using System Share’s port. Close it or restart the computer.",
    err_generico: "Couldn’t sync:",
    nunca: "Not yet", agora: "just now", aindaNao: "Not connected yet",
    v_pasta: "Choose the folder to keep identical on both PCs.",
    v_endereco: "Type the other PC’s address.",
    v_chave: "Use at least 8 characters.",
    l_recebido: "Received", l_reaproveitado: (p) => `${p}% was already here`, l_removido: "Moved to System Share’s trash",
    l_conflito: (c) => `Both PCs changed it. This PC’s version was kept as “${c}”.`,
    l_adiado: "Changed during sync; it goes next round.",
    l_locais: (n) => n === 1 ? "1 change found on this PC" : `${n} changes found on this PC`,
    sistema: { Windows: "Windows", macOS: "macOS", Linux: "Linux" },
    versao: (v) => `System Share ${v}`, verificarAtualizacao: "Check for updates", verificando: "Checking…",
    verNovidades: "See what’s new and download",
    up_disponivel: (v) => `System Share ${v} is available.`,
    up_em_dia: "You’re on the latest version.",
    up_nenhuma: "No versions have been published yet.",
    up_erro: "Couldn’t check right now. Check your internet connection.",
  },
};

let idioma = localStorage.getItem("idioma") || (navigator.language.toLowerCase().startsWith("pt") ? "pt" : "en");
const T = () => TEXTOS[idioma];

/* ---------- Ponte com o Tauri (ou dados de demonstração no navegador) ---------- */

const tauri = window.__TAURI__;
const api = tauri
  ? {
      visao: () => tauri.core.invoke("obter_visao"),
      iniciar: (config) => tauri.core.invoke("iniciar", { config }),
      parar: () => tauri.core.invoke("parar"),
      escolherPasta: () => tauri.core.invoke("escolher_pasta"),
      abrirPasta: (caminho) => tauri.core.invoke("abrir_pasta", { caminho }),
      idioma: (i) => tauri.core.invoke("definir_idioma", { idioma: i }),
      ouvir: (fn) => tauri.event.listen("systemshare", (e) => fn(e.payload)),
      verificarAtualizacao: () => tauri.core.invoke("verificar_atualizacao"),
      abrirAtualizacao: (url) => tauri.core.invoke("abrir_pagina_atualizacao", { url }),
      ouvirAtualizacao: (fn) => tauri.event.listen("systemshare-atualizacao", (e) => fn(e.payload)),
    }
  : demoApi(new URLSearchParams(location.search).get("demo") || "sincronizado");

/* ---------- Estado da janela ---------- */

let visao = null;
let pastaEscolhida = "";
let atualizacao = null;
let verificandoManual = false;
let mostrarResultado = false;
const $ = (id) => document.getElementById(id);

const ICONES = {
  recebido: '<path d="M8 2v8M4.5 6.5 8 10l3.5-3.5M2.5 11.5v2h11v-2"/>',
  enviado: '<path d="M8 10V2M4.5 5.5 8 2l3.5 3.5M2.5 11.5v2h11v-2"/>',
  removido: '<path d="M3 4.5h10M6.5 4.5V3h3v1.5M4.5 4.5l.6 9h5.8l.6-9"/>',
  conflito: '<path d="M3 5.5h6.5v8H3zM6.5 2.5H13v8h-1.5"/>',
  adiado: '<circle cx="8" cy="8" r="5.5"/><path d="M8 5v3l2 1.5"/>',
  aviso: '<path d="M8 2.5 14 13H2zM8 6.5v3M8 11.2v.1"/>',
  outro: '<circle cx="8" cy="8" r="2"/>',
};

/* Traduz as mensagens do motor (em português) para itens da lista. */
function lerLinha(texto) {
  const t = texto.trim();
  let m;
  if ((m = t.match(/^↓ (.+?)(?: \((\d+)% reaproveitado\))?$/))) return { tipo: "recebido", arquivo: m[1], nota: m[2] ? T().l_reaproveitado(m[2]) : T().l_recebido };
  if ((m = t.match(/^✕ (.+)$/))) return { tipo: "removido", arquivo: m[1], nota: T().l_removido };
  if ((m = t.match(/^! conflito em (.+?): .*"(.+)"$/))) return { tipo: "conflito", arquivo: m[1], nota: T().l_conflito(m[2]) };
  if ((m = t.match(/^~ (.+?): /))) return { tipo: "adiado", arquivo: m[1], nota: T().l_adiado };
  if ((m = t.match(/^(\d+) mudança/))) return { tipo: "enviado", arquivo: "", nota: T().l_locais(Number(m[1])) };
  if ((m = t.match(/^! (?:\[[^\]]*\] )?(.+)$/))) return { tipo: "aviso", arquivo: "", nota: humanizarErro(m[1]) };
  return { tipo: "outro", arquivo: "", nota: t };
}

function humanizarErro(det) {
  const d = (det || "").toLowerCase();
  if (d.includes("recusou a conexão") || d.includes("senha de pareamento")) return T().err_senha;
  if (d.includes("10061") || d.includes("refused") || d.includes("recusad")) return T().err_recusada;
  if (d.includes("10060") || d.includes("timed out") || d.includes("tempo limite") || d.includes("unreachable") || d.includes("10065")) return T().err_tempo;
  if (d.includes("10048") || d.includes("in use") || d.includes("em uso")) return T().err_porta;
  return `${T().err_generico} ${det}`;
}

const escapar = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

function relativo(ms) {
  if (!ms) return T().nunca;
  const seg = Math.round((ms - Date.now()) / 1000);
  if (seg > -10) return T().agora;
  const rtf = new Intl.RelativeTimeFormat(idioma === "pt" ? "pt-BR" : "en", { numeric: "auto" });
  if (seg > -3600) return rtf.format(Math.round(seg / 60) || -1, "minute");
  if (seg > -86400) return rtf.format(Math.round(seg / 3600), "hour");
  return rtf.format(Math.round(seg / 86400), "day");
}

function hora(ms) {
  return new Date(ms).toLocaleTimeString(idioma === "pt" ? "pt-BR" : "en", { hour: "2-digit", minute: "2-digit" });
}

function papelAtual() {
  return document.querySelector('input[name="papel"]:checked').value;
}

function enderecoLocal() {
  const porta = visao?.config?.papel?.tipo === "servidor" ? visao.config.papel.porta : visao?.porta_padrao || 47800;
  return `${visao?.ip_local || "?"}:${porta}`;
}

/* ---------- Desenho ---------- */

function aplicarTextos() {
  document.documentElement.lang = idioma === "pt" ? "pt-BR" : "en";
  document.querySelectorAll("[data-t]").forEach((el) => {
    const v = T()[el.dataset.t];
    if (typeof v === "string") el.textContent = v;
  });
  document.querySelectorAll("[data-t-placeholder]").forEach((el) => (el.placeholder = T()[el.dataset.tPlaceholder]));
  document.querySelectorAll(".idioma button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.idioma === idioma)));
  $("mostrar").textContent = $("chave").type === "password" ? T().mostrar : T().ocultar;
}

function desenharPlacas() {
  const este = visao.este_pc;
  $("este-nome").textContent = este.nome;
  $("este-meta").innerHTML = escapar(T().sistema[este.sistema] || este.sistema) + (este.dispositivo ? ` · <span class="id">${escapar(este.dispositivo.slice(0, 8))}</span>` : "");

  const inst = visao.instantaneo;
  const placaOutro = $("placa-outro");
  if (inst.par_dispositivo) {
    placaOutro.removeAttribute("data-vazia");
    $("outro-nome").textContent = inst.par_endereco.replace(/:\d+$/, "");
    $("outro-meta").innerHTML = `<span class="id">${escapar(inst.par_dispositivo.slice(0, 8))}</span>`;
  } else {
    placaOutro.setAttribute("data-vazia", "");
    const alvo = visao.config?.papel?.tipo === "cliente" ? visao.config.papel.endereco.replace(/:\d+$/, "") : null;
    $("outro-nome").textContent = alvo || T().aindaNao;
    $("outro-meta").textContent = "";
  }
}

function desenharEstado() {
  const inst = visao.instantaneo;
  const estado = inst.rodando ? inst.estado || "sincronizando" : "parado";
  $("selo").dataset.estado = estado;
  $("estado-texto").textContent = T()[`st_${estado}`];

  const det = $("detalhe");
  det.removeAttribute("data-tom");
  const par = inst.par_endereco || visao.config?.papel?.endereco || "";
  if (!inst.rodando) {
    if (inst.detalhe) {
      det.dataset.tom = "erro";
      det.textContent = humanizarErro(inst.detalhe);
    } else {
      det.textContent = visao.config ? T().dt_parado_cfg : T().dt_parado;
    }
  } else if (estado === "sem_conexao") {
    det.dataset.tom = "erro";
    det.textContent = humanizarErro(inst.detalhe);
  } else if (estado === "aguardando") {
    det.innerHTML = T().dt_aguardando(escapar(enderecoLocal()));
  } else if (estado === "sincronizado") {
    det.innerHTML = T().dt_conectado(escapar(par.replace(/:\d+$/, "")));
  } else if (inst.detalhe.startsWith("Conectando")) {
    det.innerHTML = T().dt_conectando(escapar(par));
  } else {
    det.textContent = T().dt_sincronizando;
  }

  $("resumo-pasta").textContent = visao.config?.pasta || "—";
  $("resumo-pasta").title = visao.config?.pasta || "";
  $("abrir-pasta").hidden = !visao.config?.pasta;
  $("resumo-ultima").textContent = relativo(inst.ultima_rodada);

  const rodando = inst.rodando;
  $("parar").hidden = !rodando;
  $("iniciar").textContent = rodando ? T().aplicar : T().comecar;
  desenharPlacas();
}

function desenharLog() {
  const itens = visao.instantaneo.log.slice(0, 80);
  $("log-vazio").hidden = itens.length > 0;
  $("log").innerHTML = itens
    .map((l) => {
      const i = lerLinha(l.texto);
      return `<li data-tipo="${i.tipo}"><svg viewBox="0 0 16 16" aria-hidden="true">${ICONES[i.tipo]}</svg><span class="texto">${
        i.arquivo ? `<span class="arquivo">${escapar(i.arquivo)}</span> ` : ""
      }<span class="nota">${escapar(i.nota)}</span></span><time>${hora(l.quando)}</time></li>`;
    })
    .join("");
}

function desenharFormulario() {
  const cfg = visao.config;
  if (cfg) {
    pastaEscolhida = cfg.pasta;
    $("pasta").value = cfg.pasta;
    $("chave").value = cfg.chave;
    $(cfg.papel.tipo === "cliente" ? "papel-cliente" : "papel-servidor").checked = true;
    if (cfg.papel.tipo === "cliente") $("endereco").value = cfg.papel.endereco;
  }
  desenharPapel();
  // A configuração fica aberta na primeira vez e quando algo precisa de atenção.
  $("config").open = !cfg || !visao.instantaneo.rodando;
}

function desenharPapel() {
  const cliente = papelAtual() === "cliente";
  $("campo-endereco").hidden = !cliente;
  $("campo-endereco-local").hidden = cliente;
  $("ajuda-papel").textContent = cliente ? T().ajudaCliente : T().ajudaServidor;
  $("endereco-local").textContent = enderecoLocal();
}

function desenharTudo() {
  aplicarTextos();
  desenharAtualizacao();
  desenharEstado();
  desenharLog();
  desenharPapel();
}

/* Aviso de versão nova no topo; no rodapé, a versão instalada e o resultado da verificação manual. */
function desenharAtualizacao() {
  const a = atualizacao;
  $("versao-atual").textContent = T().versao(a?.atual || "");
  const botao = $("verificar-atualizacao");
  botao.disabled = verificandoManual;
  botao.textContent = verificandoManual ? T().verificando : T().verificarAtualizacao;

  const novo = Boolean(a?.disponivel && a.url);
  $("aviso-atualizacao").hidden = !novo;
  if (novo) $("aviso-texto").textContent = T().up_disponivel(a.ultima);

  const status = $("versao-status");
  status.dataset.tom = "";
  if (!mostrarResultado || verificandoManual || !a?.verificado_em) status.textContent = "";
  else if (a.disponivel) { status.textContent = T().up_disponivel(a.ultima); status.dataset.tom = "novo"; }
  else if (a.erro) status.textContent = T().up_erro;
  else if (!a.ultima) status.textContent = T().up_nenhuma;
  else status.textContent = T().up_em_dia;
}

async function verificarAgora() {
  verificandoManual = true;
  mostrarResultado = true;
  desenharAtualizacao();
  try {
    atualizacao = await api.verificarAtualizacao();
  } catch {
    atualizacao = { ...(atualizacao || {}), erro: "falha", verificado_em: Date.now() };
  }
  verificandoManual = false;
  desenharAtualizacao();
}

/* A assinatura: a mancha surge na metade de origem e se imprime na outra. */
function pintar(origem) {
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  const [a, b] = origem === "este" ? ["placa-este", "placa-outro"] : ["placa-outro", "placa-este"];
  const ma = $(a).querySelector(".mancha"), mb = $(b).querySelector(".mancha");
  [ma, mb].forEach((m) => m.classList.remove("ativa", "impressa"));
  void ma.offsetWidth;
  ma.classList.add("ativa");
  mb.classList.add("ativa", "impressa");
}

/* ---------- Eventos do motor ---------- */

function aoEvento(ev) {
  const inst = visao.instantaneo;
  if (ev.tipo === "estado") {
    inst.estado = ev.estado;
    inst.detalhe = ev.detalhe;
    inst.rodando = true;
  } else if (ev.tipo === "log") {
    inst.log.unshift({ quando: Date.now(), texto: ev.texto });
    inst.log.length = Math.min(inst.log.length, 200);
    desenharLog();
  } else if (ev.tipo === "rodada") {
    inst.ultima_rodada = Date.now();
    const s = ev.stats;
    if (s.received + s.deleted + s.conflicts > 0) pintar("outro");
    else if (s.sent > 0) pintar("este");
  } else if (ev.tipo === "par") {
    inst.par_dispositivo = ev.dispositivo;
    inst.par_endereco = ev.endereco;
  }
  desenharEstado();
}

/* ---------- Formulário ---------- */

function validar() {
  const erros = {};
  if (!pastaEscolhida) erros.pasta = T().v_pasta;
  if (papelAtual() === "cliente" && !$("endereco").value.trim()) erros.endereco = T().v_endereco;
  if ([...$("chave").value].length < 8) erros.chave = T().v_chave;
  for (const campo of ["pasta", "endereco", "chave"]) {
    $(`erro-${campo}`).textContent = erros[campo] || "";
    $(campo).setAttribute("aria-invalid", String(Boolean(erros[campo])));
  }
  return Object.keys(erros).length === 0;
}

async function enviar(e) {
  e.preventDefault();
  $("erro-geral").textContent = "";
  if (!validar()) return;
  const papel = papelAtual() === "cliente"
    ? { tipo: "cliente", endereco: $("endereco").value.trim(), intervalo: 60 }
    : { tipo: "servidor", porta: visao.porta_padrao };
  const botao = $("iniciar");
  botao.disabled = true;
  botao.setAttribute("aria-busy", "true");
  botao.textContent = T().iniciando;
  try {
    await api.iniciar({ pasta: pastaEscolhida, chave: $("chave").value, papel });
    visao = await api.visao();
    $("config").open = false;
  } catch (err) {
    $("erro-geral").textContent = humanizarErro(String(err));
  } finally {
    botao.disabled = false;
    botao.removeAttribute("aria-busy");
    desenharEstado();
  }
}

function gerarSenha() {
  const alfabeto = "abcdefghjkmnpqrstuvwxyz23456789";
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  const s = [...bytes].map((b) => alfabeto[b % alfabeto.length]).join("");
  return s.match(/.{4}/g).join("-");
}

function ligar() {
  $("form").addEventListener("submit", enviar);
  document.querySelectorAll('input[name="papel"]').forEach((r) => r.addEventListener("change", desenharPapel));
  $("escolher").addEventListener("click", async () => {
    const p = await api.escolherPasta();
    if (p) {
      pastaEscolhida = p;
      $("pasta").value = p;
      $("erro-pasta").textContent = "";
      $("pasta").setAttribute("aria-invalid", "false");
    }
  });
  $("mostrar").addEventListener("click", () => {
    const visivel = $("chave").type === "password";
    $("chave").type = visivel ? "text" : "password";
    $("mostrar").setAttribute("aria-pressed", String(visivel));
    $("mostrar").textContent = visivel ? T().ocultar : T().mostrar;
  });
  $("gerar").addEventListener("click", () => {
    $("chave").value = gerarSenha();
    $("chave").type = "text";
    $("mostrar").setAttribute("aria-pressed", "true");
    $("mostrar").textContent = T().ocultar;
    $("erro-chave").textContent = "";
  });
  $("copiar").addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(enderecoLocal());
      $("copiar").textContent = T().copiado;
      setTimeout(() => ($("copiar").textContent = T().copiar), 1500);
    } catch {
      /* sem permissão de área de transferência: o endereço continua selecionável */
    }
  });
  $("parar").addEventListener("click", async () => {
    await api.parar();
    visao = await api.visao();
    desenharEstado();
    $("config").open = true;
  });
  $("verificar-atualizacao").addEventListener("click", verificarAgora);
  $("baixar-atualizacao").addEventListener("click", () => atualizacao?.url && api.abrirAtualizacao(atualizacao.url));
  $("abrir-pasta").addEventListener("click", () => visao.config && api.abrirPasta(visao.config.pasta));
  document.querySelectorAll(".idioma button").forEach((b) =>
    b.addEventListener("click", () => {
      idioma = b.dataset.idioma;
      localStorage.setItem("idioma", idioma);
      api.idioma(idioma).catch(() => {});
      desenharTudo();
    }),
  );
  // Mantém "há 2 minutos" atualizado.
  setInterval(() => visao && ($("resumo-ultima").textContent = relativo(visao.instantaneo.ultima_rodada)), 20000);
}

async function iniciarJanela() {
  visao = await api.visao();
  atualizacao = visao.atualizacao || null;
  api.idioma(idioma).catch(() => {});
  desenharFormulario();
  desenharTudo();
  ligar();
  api.ouvir(aoEvento);
  api.ouvirAtualizacao((a) => {
    atualizacao = a;
    desenharAtualizacao();
  });
}

iniciarJanela();

/* ---------- Demonstração no navegador (fora do Tauri) ---------- */

function demoApi(cenario) {
  const agora = Date.now();
  const cfg = { pasta: "C:\\Users\\ana\\Documentos\\Projetos", chave: "k7qm-2xpd-9tfa-hw3c", papel: { tipo: "servidor", porta: 47800 } };
  const log = [
    { quando: agora - 40e3, texto: "  ↓ fotos/viagem-2026/praia-07.jpg" },
    { quando: agora - 42e3, texto: "  ↓ planilhas/orcamento-dezembro.xlsx (94% reaproveitado)" },
    { quando: agora - 300e3, texto: '  ! conflito em notas/reuniao.docx: a versão deste PC foi guardada como "reuniao (conflito 3fa1c2d9 2026-12-06 14h30).docx"' },
    { quando: agora - 310e3, texto: "  ✕ rascunhos/antigo.txt" },
    { quando: agora - 900e3, texto: "  3 mudança(s) local(is) detectada(s)" },
  ];
  const base = {
    config: cfg,
    ip_local: "192.168.0.14",
    porta_padrao: 47800,
    atualizacao: { atual: "0.1.0", ultima: cenario === "atualizacao" ? "0.2.0" : null, disponivel: cenario === "atualizacao", url: "https://github.com/oigorbrazil/systemshare/releases/tag/v0.2.0", verificado_em: agora - 60e3, erro: null },
    este_pc: { nome: "ANA-NOTEBOOK", sistema: "Windows", dispositivo: "a91f03be55d2c7e1" },
    instantaneo: { rodando: true, estado: "sincronizado", detalhe: "Conectado a 192.168.0.20", ultima_rodada: agora - 40e3, ultima_mudanca: agora - 40e3, par_dispositivo: "3fa1c2d9e8b74a60", par_endereco: "192.168.0.20", log },
  };
  const cenarios = {
    sincronizado: {},
    atualizacao: {},
    primeira: { config: null, este_pc: { ...base.este_pc, dispositivo: null }, instantaneo: { rodando: false, estado: null, detalhe: "", ultima_rodada: null, par_dispositivo: null, par_endereco: null, log: [] } },
    aguardando: { instantaneo: { ...base.instantaneo, estado: "aguardando", detalhe: "Aguardando", par_dispositivo: null, par_endereco: null, log: [] } },
    erro: { config: { ...cfg, papel: { tipo: "cliente", endereco: "192.168.0.20:47800", intervalo: 60 } }, instantaneo: { ...base.instantaneo, estado: "sem_conexao", detalhe: "o outro PC recusou a conexão (senha de pareamento diferente ou versão incompatível): failed to fill whole buffer", par_dispositivo: null, par_endereco: null } },
  };
  const v = { ...base, ...(cenarios[cenario] || {}) };
  return {
    visao: async () => structuredClone(v),
    iniciar: async () => {},
    parar: async () => { v.instantaneo.rodando = false; },
    escolherPasta: async () => "C:\\Users\\ana\\Documentos\\Projetos",
    abrirPasta: async () => {},
    idioma: async () => {},
    verificarAtualizacao: () => new Promise((ok) => setTimeout(() => ok(structuredClone(v.atualizacao)), 700)),
    abrirAtualizacao: async () => {},
    ouvirAtualizacao: () => {},
    ouvir: (fn) => {
      if (cenario === "sincronizado") setTimeout(() => fn({ tipo: "rodada", stats: { received: 1, sent: 0, deleted: 0, conflicts: 0, skipped: 0 } }), 600);
    },
  };
}

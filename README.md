# System Share

Mantém uma pasta igual em dois PCs (Windows ↔ macOS ↔ Linux), direto pela rede, sem nuvem.

## App (Tauri)

```
cargo run -p systemshare-app          # rodar em desenvolvimento
cargo install tauri-cli; cd app; cargo tauri build   # gerar o instalador (.msi/.exe, .dmg)
```

Uma janela só: estado (este PC ↔ outro PC), pasta, atividade recente e, em **Configuração**, pasta, papel
("Espera o outro PC" ou "Conecta no outro PC"), endereço e senha (com botão para gerar uma). Em português e inglês.

- Fechar a janela só esconde: o app continua na **bandeja** sincronizando. Clique no ícone para abrir; "Sair" encerra.
- A configuração fica em `%APPDATA%\app.systemshare.sync\config.json` (macOS: `~/Library/Application Support/app.systemshare.sync/`).
  Se ela existe, o app já começa sincronizando ao abrir.
- **Atualizações**: 20 s depois de abrir e a cada 12 h, o app consulta a última versão publicada em
  [Releases](https://github.com/oigorbrazil/systemshare/releases) (sem enviar nada além do número da versão). Se houver
  uma mais nova, aparece um aviso com o link da página dela; no rodapé há "Verificar atualizações". Para publicar uma
  versão: suba `version` em `app/Cargo.toml` e `app/tauri.conf.json`, gere os instaladores e crie um release com a tag
  `vX.Y.Z` (ex.: `gh release create v0.2.0 instaladores/*`).
- A UI é HTML/CSS/JS puro em `app/ui/`; abrir `index.html?demo=sincronizado` num navegador mostra dados de exemplo.

## Linha de comando

No PC que fica esperando (ex.: o Mac):

```
systemshare servir ~/Pasta --chave "uma senha longa"
```

No outro PC (ex.: o Windows):

```
systemshare conectar C:\Pasta 192.168.0.20:47800 --chave "uma senha longa"
```

`systemshare status <pasta>` mostra o ID do dispositivo e quantos arquivos estão no índice.

Compilar: `cargo build --release`. No macOS, compile no próprio Mac (ou use `cargo build --target aarch64-apple-darwin`).

## Como funciona

- **Índice** (`.systemshare/index.json`): cada arquivo tem tamanho, mtime, hash BLAKE3, um **vetor de versão** e a
  lista de **pedaços** (FastCDC, 16–256 KiB, média 64 KiB). Só relê o arquivo quando tamanho ou mtime mudam.
- **Rodada**: handshake → scan → troca de índices → plano → transferência → exclusões → grava o índice.
- **Só o que falta** (delta): o receptor pede apenas os pedaços que não tem em **nenhum** arquivo local e monta o
  resto copiando do disco, conferindo o hash de cada pedaço. Editar o meio de um arquivo grande manda só os
  pedaços em volta da edição; renomear ou mover não retransmite nada.
- **Na hora** (`watch.rs`): o cliente observa a pasta (ReadDirectoryChangesW/FSEvents/inotify) e sincroniza
  ~1 s depois que ela fica quieta. Ele também mantém uma conexão de avisos com o servidor, que avisa quando a
  pasta *dele* muda. `--intervalo` (padrão 60 s) virou só uma verificação geral de segurança.
- **Regras** (`sync::plan`, determinísticas, então os dois lados concordam):
  - versão remota mais nova → baixa; local mais nova → o outro lado baixa;
  - exclusão vira **tombstone** e se propaga;
  - edições concorrentes → vence a mais recente, e a outra é guardada como `nome (conflito <id> <data UTC>).ext`;
  - edição vence exclusão concorrente;
  - mesmo conteúdo → só ajusta a versão.
- **Segurança dos dados**: escrita em arquivo temporário + rename, hash conferido antes de aplicar, arquivo que
  mudou durante a rodada é adiado, e tudo que é sobrescrito ou apagado vai para `.systemshare/lixeira/`.
- **Criptografia** (`secure.rs`): Noise `NNpsk0_25519_ChaChaPoly_BLAKE2s`. Chaves efêmeras X25519 a cada rodada
  (sigilo futuro) misturadas com uma chave pré-compartilhada derivada da senha por **Argon2id**. Quem não sabe a
  senha não completa o handshake; todo o tráfego (índice, nomes e conteúdo) vai cifrado com ChaCha20-Poly1305,
  e quadros adulterados, repetidos ou fora de ordem são recusados. A senha nunca trafega.
- **Ignorados**: `.systemshare`, `.DS_Store`, `Thumbs.db`, `desktop.ini`, `._*`.
  Nomes inválidos no Windows são recusados ao receber no Windows. Caminhos com `..` são rejeitados.

## Limitações conhecidas (próximas etapas)

1. A segurança depende da força da senha: quem capturar um handshake pode tentar adivinhá-la offline (o Argon2id
   torna isso caro, não impossível). Próximo passo: chaves fixas por dispositivo (Noise XX) com pareamento por QR.
2. Pedaços vão sem compressão (zstd seria o próximo ganho para texto).
3. Cada rodada ainda reescaneia a pasta toda (só relê arquivos alterados, mas lista todos); pastas enormes
   pediriam usar os caminhos do evento do watcher.
4. Pastas vazias não são sincronizadas; colisões só de maiúsculas/minúsculas não são detectadas.
5. Só dois PCs, IP manual (sem descoberta mDNS), sem acesso pela internet (relay).
6. A senha fica em texto puro no `config.json` do app (próximo passo: cofre do sistema — Credential Manager/Keychain).
7. O app ainda não foi testado num Mac de verdade; não abre sozinho com o sistema.

## Licença

Código aberto sob **MIT ou Apache-2.0**, à sua escolha ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
É o padrão do ecossistema Rust: qualquer pessoa pode usar, modificar e redistribuir, inclusive em produtos
comerciais, mantendo o aviso de copyright.

Todas as dependências têm licenças permissivas e compatíveis (MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, CC0,
BSL-1.0). Cinco usam MPL-2.0, que só exige publicar alterações feitas nos próprios arquivos delas. O
funcionamento do RustDesk (AGPL) foi estudado como referência, mas nenhum código dele foi copiado.

Contribuições enviadas a este projeto são aceitas sob as mesmas duas licenças, salvo aviso em contrário.

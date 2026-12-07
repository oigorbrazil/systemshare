# Espelho

Mantém uma pasta igual em dois PCs (Windows ↔ macOS ↔ Linux), direto pela rede, sem nuvem.

## Uso

No PC que fica esperando (ex.: o Mac):

```
espelho servir ~/Pasta --chave "uma senha longa"
```

No outro PC (ex.: o Windows):

```
espelho conectar C:\Pasta 192.168.0.20:47800 --chave "uma senha longa"
```

`espelho status <pasta>` mostra o ID do dispositivo e quantos arquivos estão no índice.

Compilar: `cargo build --release`. No macOS, compile no próprio Mac (ou use `cargo build --target aarch64-apple-darwin`).

## Como funciona

- **Índice** (`.espelho/index.json`): cada arquivo tem tamanho, mtime, hash BLAKE3 e um **vetor de versão**.
  Só recalcula o hash quando tamanho ou mtime mudam.
- **Rodada**: autenticação → scan → troca de índices → plano → transferência → grava o índice.
- **Regras** (`sync::plan`, determinísticas, então os dois lados concordam):
  - versão remota mais nova → baixa; local mais nova → o outro lado baixa;
  - exclusão vira **tombstone** e se propaga;
  - edições concorrentes → vence a mais recente, e a outra é guardada como `nome (conflito <id> <data UTC>).ext`;
  - edição vence exclusão concorrente;
  - mesmo conteúdo → só ajusta a versão.
- **Segurança dos dados**: escrita em arquivo temporário + rename, hash conferido antes de aplicar, arquivo que
  mudou durante a rodada é adiado, e tudo que é sobrescrito ou apagado vai para `.espelho/lixeira/`.
- **Pareamento**: desafio-resposta com chave derivada da senha (BLAKE3). A senha nunca trafega.
- **Ignorados**: `.espelho`, `.DS_Store`, `Thumbs.db`, `desktop.ini`, `._*`.
  Nomes inválidos no Windows são recusados ao receber no Windows. Caminhos com `..` são rejeitados.

## Limitações conhecidas (próximas etapas)

1. O tráfego **não é criptografado** (só autenticado): use em rede de confiança ou VPN até entrar Noise/QUIC.
2. Envia o arquivo inteiro (ainda sem blocos/delta) e sem compressão.
3. Varredura periódica (`--intervalo`), ainda sem watcher do sistema.
4. Pastas vazias não são sincronizadas; colisões só de maiúsculas/minúsculas não são detectadas.
5. Só dois PCs, IP manual (sem descoberta mDNS), sem acesso pela internet (relay).
6. Sem interface gráfica (planejado: Tauri com ícone na bandeja).

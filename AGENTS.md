# AGENTS.md — Guia para agentes no HXCF

O HXCF é um aplicativo em Rust, para Windows e Linux, que mostra informações e configura o
headset **HyperX Cloud Flight**: nível de bateria, volume e (experimental) habilitar/desabilitar
a roda de volume (scroll). O modo do LED foi cancelado (ver `specs/004-led-mode`).

A fonte da verdade é a constituição em
[.specify/memory/constitution.md](.specify/memory/constitution.md). Este arquivo resume o
que ela exige no dia a dia. Em caso de conflito, a constituição vence.

## Antes de começar

1. **Implementação:** antes de escrever, corrigir ou refatorar qualquer código (inclusive
   `/speckit-implement`), carregue e siga a skill **`ponytail`**.
2. **Commits:** faça todo commit pela skill **`git-commit`** (Conventional Commits em
   português do Brasil). Não rode `git commit` manualmente.
3. **Fluxo Spec Kit:** `/speckit-specify` → `/speckit-plan` → `/speckit-tasks` →
   `/speckit-implement`. Todo plano verifica a constituição.
4. **Interface:** qualquer tela ou componente segue o [DESIGN.md](DESIGN.md).

## Specs existentes

| Pasta | Funcionalidade | Depende de |
|---|---|---|
| `specs/001-device-connection` | Detecção e estado de conexão do headset | — |
| `specs/002-battery-level` | Nível de bateria, carregamento e aviso de bateria baixa | 001 |
| `specs/003-volume-control` | Volume, silenciar, sincronia com a roda | 001 |
| `specs/004-led-mode` | Modo do LED — **cancelada** (headset não informa nem aceita o modo) | 001 |
| `specs/005-scroll-toggle` | Habilitar/desabilitar a roda (experimental) | 001, 003 |

## Regras de código

### Idioma e nomes

- Todo identificador do projeto em **português, sem acentos nem cedilha**.
- Convenções Rust (RFC 430):

| Item | Forma | Exemplo |
|---|---|---|
| Crate | `snake_case` / `kebab-case` no Cargo | `hxcf-nucleo` |
| Módulo, função, variável, campo | `snake_case` | `ler_nivel_bateria`, `estado_conexao` |
| Tipo, trait, variante de enum | `UpperCamelCase` | `NivelBateria`, `TransporteHid`, `ModoLed::Pulsando` |
| Constante, estático | `SCREAMING_SNAKE_CASE` | `ID_PRODUTO_CLOUD_FLIGHT` |

- Comentários, docs, mensagens de erro, textos da UI, logs e commits em português (com
  acentos normais).
- Exceções: nomes de crates externas, traits da `std` (`Display`, `From`, `Default`), siglas
  técnicas (HID, USB, LED, VID, PID).

### Arquitetura

- Comunicação com o headset fica numa crate de biblioteca separada (`hxcf-nucleo`), sem
  dependência de UI. A UI usa apenas a API pública dela.
- O núcleo expõe tipos de domínio (`NivelBateria`, `Volume`, `ModoLed`), nunca bytes brutos.
- Código específico de plataforma fica atrás de trait ou `#[cfg(target_os = ...)]`.
- I/O retorna `Result` com erros tipados. Nada de `unwrap()`/`expect()` em caminhos de I/O.
- VID/PID e IDs de relatório ficam em um único módulo de constantes, com a origem de cada
  valor.

### Segurança do dispositivo (não negociável)

- Nunca envie ao headset um comando de escrita cujo formato não esteja documentado no
  repositório.
- Leitura é o padrão; toda escrita (volume, LED, scroll) vem de uma ação explícita do usuário.
- Funcionalidades não verificadas em hardware ficam atrás de flag, desligadas por padrão.
- Em falha, mantenha o último estado conhecido, avise o usuário e não repita a escrita em loop.

### Testes

- O transporte HID é um trait com implementação simulada para testes.
- Parsing e montagem de comandos têm testes com vetores de bytes fixos, incluindo casos
  inválidos e de borda.
- `cargo test` passa sem o headset. Testes que exigem hardware usam `#[ignore]`.
- Toda correção de bug no protocolo vem com teste de regressão.

### Escopo

- Só bateria, volume, LED e scroll. Qualquer coisa além disso precisa de justificativa na spec.
- Toda dependência nova precisa de justificativa.
- Nada de abstrações para dispositivos ou plataformas fora do escopo.

## Plataformas

- **Windows:** sem administrador e sem drivers extras.
- **Linux:** sem root; o projeto fornece e documenta uma regra `udev`.
- Sem telemetria nem acesso à rede.

## Antes de entregar uma mudança

Rode, em Windows e Linux:

```
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

- Mudanças no protocolo citam a fonte do formato do comando e, quando possível, o resultado de
  um teste manual em hardware real.
- Mensagens de erro dizem o que o usuário pode fazer (ex.: "headset não encontrado — verifique
  o receptor USB / regra udev").
- Se a constituição mudar, atualize este arquivo na mesma mudança.

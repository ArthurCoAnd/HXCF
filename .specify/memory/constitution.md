# HXCF Constitution

## Core Principles

### I. Rust Multiplataforma (Windows e Linux)

O HXCF é um aplicativo para visualizar informações e configurar o headset HyperX Cloud Flight.

- Todo o código de produção MUST ser escrito em Rust (edição estável mais recente suportada
  pelo toolchain `stable`).
- Windows e Linux são plataformas de primeira classe: toda funcionalidade entregue MUST
  funcionar em ambas, ou declarar explicitamente na spec por que é limitada a uma delas.
- Código específico de plataforma MUST ficar atrás de uma abstração (trait ou módulo com
  `#[cfg(target_os = ...)]`) e nunca vazar para a lógica de domínio ou para a UI.
- O build MUST compilar sem warnings em ambas as plataformas no CI.

**Rationale**: o usuário-alvo alterna entre Windows e Linux; uma única base de código evita
divergência de comportamento entre plataformas.

### II. Núcleo de Dispositivo Isolado

- A comunicação com o headset (descoberta do dispositivo, leitura de relatórios HID, envio de
  comandos) MUST viver em uma crate de biblioteca separada (ex.: `hxcf-nucleo`), sem
  dependência de UI.
- A interface do usuário MUST consumir o núcleo apenas pela API pública dessa crate.
- O núcleo MUST expor tipos de domínio explícitos (ex.: `NivelBateria`, `Volume`, `ModoLed`)
  em vez de bytes brutos.
- Toda operação de I/O com o dispositivo MUST retornar `Result` com erros tipados; `unwrap()`
  e `expect()` são proibidos em caminhos de I/O.

**Rationale**: separar protocolo e UI permite trocar a interface, testar o protocolo em
isolamento e reaproveitar o núcleo em outras ferramentas.

### III. Segurança do Dispositivo (NÃO NEGOCIÁVEL)

- O aplicativo MUST NOT enviar ao headset comandos de escrita cujo formato não esteja
  documentado no repositório (fonte, captura ou engenharia reversa reproduzível).
- Leituras (bateria, estado) são o modo padrão; toda escrita (volume, LED, scroll) MUST ser
  uma ação explícita do usuário.
- Funcionalidades cuja viabilidade no hardware não foi confirmada (ex.: habilitar/desabilitar
  o scroll) MUST ser tratadas como experimentais: protegidas por flag, desabilitadas por padrão
  e documentadas como tal até serem verificadas em hardware real.
- Falhas de comunicação MUST deixar o dispositivo no estado anterior conhecido e reportar o
  erro ao usuário, nunca repetir escritas em loop.

**Rationale**: comandos HID incorretos podem deixar o headset em estado inesperado; o custo
de um erro é maior que o benefício de uma funcionalidade não verificada.

### IV. Testável Sem Hardware

- O transporte HID MUST ser abstraído por um trait, permitindo uma implementação simulada
  (mock) nos testes.
- Parsing de relatórios e montagem de comandos MUST ter testes unitários com vetores de bytes
  fixos, incluindo casos inválidos e de borda (bateria 0%/100%, carregando, desconectado).
- `cargo test` MUST passar sem o headset conectado; testes que exigem hardware MUST ser
  marcados `#[ignore]` e documentados.
- Toda correção de bug no protocolo MUST incluir um teste de regressão.

**Rationale**: o CI e a maioria dos contribuidores não têm o headset disponível; os testes
precisam proteger o protocolo mesmo assim.

### V. Escopo Enxuto e Simplicidade

- O escopo do produto é: ver nível de bateria, configurar volume, configurar o modo do LED e,
  se suportado pelo hardware, habilitar/desabilitar o scroll. Funcionalidades fora disso MUST
  ser justificadas na spec antes de entrar no plano.
- Dependências novas MUST ter justificativa (o que resolvem e por que não é trivial
  implementar); preferir crates amplamente usadas e mantidas.
- YAGNI: nenhuma abstração para dispositivos ou plataformas que não estão no escopo.

**Rationale**: um utilitário pequeno e focado é mais fácil de manter, auditar e distribuir.

### VI. Código em Português com Convenções Rust

- Todo identificador criado pelo projeto (crates, módulos, tipos, traits, funções, variáveis,
  constantes, variantes de enum, campos) MUST estar em português.
- A forma dos nomes MUST seguir as convenções de nomenclatura do Rust (RFC 430):
  `snake_case` para crates, módulos, funções, variáveis e campos; `UpperCamelCase` para tipos,
  traits e variantes de enum; `SCREAMING_SNAKE_CASE` para constantes e estáticos.
- Identificadores MUST NOT usar acentos nem cedilha (`nivel_bateria`, não `nível_bateria`;
  `ModoLed::Pulsacao`, não `ModoLed::Pulsação`), para evitar problemas de digitação e de
  ferramentas.
- Comentários, documentação (`///`, `//!`), mensagens de erro, textos da interface, mensagens
  de log e mensagens de commit MUST estar em português (com acentuação normal).
- Exceções permitidas: nomes impostos por crates externas, traits da biblioteca padrão
  (`Display`, `From`, `Default`), palavras-chave da linguagem e siglas técnicas consagradas
  (HID, USB, LED, VID, PID).

**Rationale**: o projeto é mantido em português; usar uma única língua no código e na
documentação reduz atrito, e as convenções Rust mantêm o código idiomático e compatível com
`clippy` e `rustfmt`.

### VII. Interface Conforme o Design System

- Toda tela, componente e estado visual MUST seguir o `DESIGN.md` (cor principal vermelho do
  Material Design, estilo Glassmorphism).
- Cores, raios, desfoque, espaçamentos e tipografia MUST vir dos tokens do `DESIGN.md`;
  valores soltos no código são proibidos.
- Textos e controles MUST manter contraste mínimo WCAG AA (4,5:1 para texto normal) sobre o
  fundo translúcido.
- Quando o sistema não oferecer desfoque real de fundo, a interface MUST usar o fallback
  opaco definido no `DESIGN.md`, sem perder legibilidade.
- Mudanças no `DESIGN.md` seguem o mesmo processo de emenda desta constituição (PR com
  justificativa).

**Rationale**: uma referência visual única mantém a interface consistente entre Windows e
Linux e evita decisões de estilo improvisadas em cada feature.

## Restrições Técnicas

- **Linguagem/Toolchain**: Rust `stable`; `cargo fmt` e `cargo clippy -- -D warnings`
  obrigatórios.
- **Acesso HID**: SHOULD usar a crate `hidapi` (ou equivalente justificado) para cobrir
  Windows e Linux com a mesma API.
- **Linux**: o projeto MUST fornecer regra `udev` documentada para acesso ao dispositivo sem
  `root`; o aplicativo MUST NOT exigir execução como superusuário.
- **Windows**: o aplicativo MUST funcionar sem privilégios de administrador e sem drivers
  adicionais.
- **Identificação do dispositivo**: VID/PID e IDs de relatório suportados MUST estar
  centralizados em um único módulo de constantes, com referência à origem de cada valor.
- **Privacidade**: o aplicativo MUST NOT enviar dados pela rede (sem telemetria).

## Fluxo de Desenvolvimento e Qualidade

- Trabalho segue o fluxo Spec Kit: `/speckit-specify` → `/speckit-plan` → `/speckit-tasks` →
  `/speckit-implement`; o plano MUST incluir a verificação desta constituição.
- Toda mudança MUST passar, em Windows e Linux, por: `cargo fmt --check`,
  `cargo clippy -- -D warnings` e `cargo test`.
- Mudanças no protocolo do dispositivo MUST citar a fonte do formato do comando e, quando
  possível, registrar o resultado de um teste manual em hardware real na descrição do PR.
- Mensagens de erro exibidas ao usuário MUST ser acionáveis (ex.: "headset não encontrado —
  verifique o dongle USB / regra udev").

## Ferramentas de Agentes

- Antes de qualquer execução de implementação (escrever, corrigir ou refatorar código,
  incluindo `/speckit-implement`), o agente MUST carregar e seguir a skill `ponytail`.
- Todo commit MUST ser feito pela skill `git-commit` (Conventional Commits em português do
  Brasil); commits manuais fora da skill não são permitidos para agentes.
- O `AGENTS.md` na raiz do repositório é o guia de execução para agentes. Ele MUST refletir
  esta constituição e MUST ser atualizado na mesma mudança que emendar a constituição.

## Governance

- Esta constituição prevalece sobre outras práticas do projeto, inclusive sobre o `AGENTS.md`
  e o `DESIGN.md`. Em caso de conflito, a constituição vence até ser emendada.
- **Emendas**: propostas via PR alterando `.specify/memory/constitution.md`, com justificativa
  e avaliação de impacto em specs, planos, tarefas, `AGENTS.md` e `DESIGN.md`.
- **Versionamento** (SemVer):
  - MAJOR: remoção ou redefinição incompatível de princípios ou regras de governança.
  - MINOR: novo princípio/seção ou expansão material de orientação.
  - PATCH: esclarecimentos, redação e correções sem mudança semântica.
- **Conformidade**: todo plano (`/speckit-plan`) e toda revisão de PR MUST verificar aderência
  aos princípios; violações MUST ser justificadas explicitamente na seção de complexidade do
  plano ou corrigidas.
- **Guia de execução**: use o `AGENTS.md` para orientação de desenvolvimento no dia a dia.

**Version**: 1.1.0 | **Ratified**: 2026-12-09 | **Last Amended**: 2026-12-09

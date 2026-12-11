# Feature Specification: Habilitar/Desabilitar Scroll (Roda de Volume)

**Feature Branch**: `005-scroll-toggle`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Se possível, desabilitar ou habilitar o scroll do HyperX Cloud Flight."

## Clarifications

### Session 2026-12-10

- Q: Caso o headset não possua comando próprio para desligar a roda de volume, como o modo alternativo (pelo aplicativo) deve bloquear os giros e lidar com limitações entre Windows e Linux sem privilégios de administrador ou root? → A: Interceptar o evento da roda antes do sistema operacional (sem salto audível); se uma plataforma ou sessão (ex.: Wayland no Linux) não permitir isso sem root/admin, declarar a limitação e marcar o modo alternativo como indisponível nela com aviso claro.
- Q: No modo alternativo ("enquanto o aplicativo estiver aberto"), o que deve acontecer quando o usuário fecha a janela principal do HXCF? → A: O aplicativo pode permanecer minimizado na bandeja do sistema (system tray) para manter o scroll desabilitado enquanto a janela estiver fechada; a roda só volta a funcionar quando o aplicativo é encerrado completamente.
- Q: Em quais estados de conexão (feature 001) o interruptor de scroll deve ficar habilitado, e como o aplicativo deve reagir se aplicar ou reaplicar o estado falhar (inclusive ao reconectar)? → A: Habilitar o interruptor somente no estado "Conectado"; em qualquer falha (manual ou ao reaplicar na reconexão), manter/reverter a interface para o último estado efetivamente confirmado, exibir erro acionável e nunca repetir a escrita automaticamente.
- Q: No modo alternativo (pelo aplicativo), quando o scroll do headset estiver desabilitado, as teclas ou rodas de volume de outros periféricos (como o teclado do usuário) devem continuar funcionando normalmente? → A: Sim: bloquear exclusivamente os eventos da roda do HyperX Cloud Flight; teclas e controles de volume de outros periféricos (teclado, mouse, etc.) devem continuar funcionando normalmente.
- Q: Se o usuário desativar a opção experimental nas configurações (o que restaura a roda ao normal) e voltar a ativá-la depois, em qual estado o scroll deve iniciar? → A: Restaurar a última escolha salva (se o scroll estava desabilitado antes, volta a ficar desabilitado automaticamente ao reativar a opção experimental).
- Q: (Revisão 2026-12-10 para Windows) Como o modo alternativo deve operar no Windows sem privilégios de administrador nem drivers extras? → A: Detectar os giros exclusivamente do Cloud Flight via Raw Input (`WM_INPUT`) e reverter imediatamente o volume pelo Core Audio, aceitando um breve salto audível de fração de segundo.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Desabilitar a roda de volume (Priority: P1)

O usuário desativa a roda de volume (scroll) do headset para evitar mudanças acidentais de
volume, por exemplo ao ajustar o headset na cabeça.

**Why this priority**: é o objetivo da feature; sem ele não há valor entregue.

**Independent Test**: desativar o scroll no aplicativo, girar a roda do headset e confirmar que
o volume não muda.

**Acceptance Scenarios**:

1. **Given** o scroll habilitado, **When** o usuário o desabilita no aplicativo, **Then** girar
   a roda do headset não altera mais o volume.
2. **Given** o scroll desabilitado, **When** o usuário o habilita novamente, **Then** a roda
   volta a alterar o volume.

---

### User Story 2 - Manter a escolha entre sessões (Priority: P2)

A escolha do usuário continua valendo depois de reiniciar o computador ou desligar e ligar o
headset, enquanto o aplicativo estiver em execução.

**Why this priority**: sem isso, o usuário teria que desativar a roda toda vez.

**Independent Test**: desabilitar o scroll, desligar e religar o headset e confirmar que a roda
continua sem efeito.

**Acceptance Scenarios**:

1. **Given** o scroll desabilitado, **When** o headset é desligado e religado, **Then** o
   scroll continua desabilitado assim que o headset reconecta.
2. **Given** o scroll desabilitado, **When** o computador é reiniciado e o aplicativo é aberto,
   **Then** o scroll continua desabilitado.

---

### Edge Cases

- A janela principal é fechada com o scroll desabilitado: o aplicativo pode permanecer em segundo plano na bandeja do sistema (system tray), mantendo o scroll desabilitado no modo alternativo.
- O aplicativo é encerrado completamente (ex.: via opção "Sair" na bandeja) com o scroll desabilitado: no modo pelo headset, a roda continua desabilitada; no modo alternativo, a roda volta a funcionar imediatamente, e o usuário já foi avisado.
- O aplicativo trava: a roda não pode ficar permanentemente inutilizável; reiniciar o headset
  ou o computador deve restaurar o comportamento normal.
- O controle de volume pelo aplicativo (feature 003) continua funcionando com o scroll
  desabilitado.
- Plataforma ou sessão sem suporte à interceptação sem privilégios elevados (ex.: Wayland no Linux) no modo alternativo: o controle de scroll fica indisponível com aviso claro explicando a limitação da plataforma, sem solicitar root/admin e sem tentar reverter o volume após a mudança.
- Headset fora do estado "Conectado" ("Headset desligado/fora de alcance", "Headset não encontrado", "Sem permissão" ou "Ocupado"): o interruptor de scroll fica desabilitado e não aceita alterações.
- Falha ao aplicar ou reaplicar o estado do scroll (manual ou na reconexão): a interface mantém ou reverte para o último estado efetivamente confirmado, exibe uma mensagem de erro acionável e não repete a escrita automaticamente.
- Outros periféricos de entrada (ex.: teclas de volume do teclado ou controles de mídia de outros dispositivos) no modo alternativo: continuam funcionando normalmente mesmo com o scroll do headset desabilitado.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Usuários MUST poder habilitar e desabilitar o efeito da roda de volume do
  headset.
- **FR-002**: Com o scroll desabilitado, girar a roda do HyperX Cloud Flight MUST NOT alterar o volume do headset nem de nenhum outro dispositivo, e o bloqueio MUST afetar exclusivamente a roda do headset (teclas e controles de volume de outros periféricos, como teclado ou mouse, MUST continuar funcionando normalmente).
- **FR-003**: O sistema MUST lembrar a escolha do usuário e reaplicá-la quando o headset
  reconectar ou o aplicativo reiniciar.
- **FR-004**: A funcionalidade MUST ser marcada como experimental, ficar desligada por padrão
  e só aparecer após o usuário ativá-la nas configurações.
- **FR-005**: O scroll MUST voltar ao comportamento normal sempre que a funcionalidade experimental for desativada nas configurações, o aplicativo for desinstalado ou o headset for reiniciado sem o aplicativo. Desativar a funcionalidade experimental MUST preservar a última preferência de scroll salva, de modo que, ao reativar a opção experimental posteriormente, a escolha anterior seja restaurada automaticamente.
- **FR-006**: O sistema MUST mostrar claramente o estado atual do scroll (habilitado ou
  desabilitado).
- **FR-007**: O sistema MUST desabilitar o scroll por comando ao headset quando esse comando existir e estiver verificado. Se não existir, MUST usar o modo alternativo enquanto o aplicativo estiver em execução (incluindo minimizado na bandeja do sistema): no Linux, interceptando o evento da roda antes do sistema operacional via `evdev` (`EVIOCGRAB`, sem salto audível); no Windows sem privilégios de administrador, detectando os giros exclusivamente do headset via Raw Input (`WM_INPUT`) e revertendo imediatamente o volume via Core Audio (aceitando breve salto audível). Se alguma sessão ou plataforma não permitir nenhum desses mecanismos sem privilégios elevados, o sistema MUST declarar a limitação e marcar o modo alternativo como indisponível com aviso claro e acionável.
- **FR-008**: No modo alternativo, o sistema MUST informar ao usuário que a roda volta a
  funcionar quando o aplicativo é encerrado completamente (inclusive saindo da bandeja do sistema).
- **FR-009**: O sistema MUST mostrar qual dos dois modos está em uso (pelo headset ou pelo
  aplicativo).
- **FR-010**: O aplicativo MUST permitir permanecer minimizado na bandeja do sistema (system tray) ao fechar a janela principal, oferecendo ações explícitas para reabrir a janela e para encerrar o aplicativo completamente (justificativa de escopo conforme Princípio V da constituição: manter o modo alternativo ativo em segundo plano sem obrigar a janela a permanecer aberta).
- **FR-011**: O interruptor de scroll MUST ficar habilitado somente quando o estado de conexão (feature 001) for "Conectado" (e o modo ativo estiver disponível na plataforma); em qualquer outro estado ("Headset desligado/fora de alcance", "Headset não encontrado", "Sem permissão" ou "Ocupado"), o controle MUST ficar desabilitado.
- **FR-012**: Em caso de falha ao aplicar ou reaplicar o estado do scroll (em ação manual ou na reconexão), o sistema MUST manter ou reverter a interface para o último estado efetivamente confirmado, exibir uma mensagem de erro acionável e MUST NOT repetir a escrita automaticamente.

### Key Entities

- **Preferência de Scroll**: estado escolhido (`habilitado`/`desabilitado`, preservado mesmo quando a opção experimental é temporariamente desativada) e funcionalidade experimental ativada (`sim`/`não`, padrão `não`).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com o scroll desabilitado, 100% dos giros da roda em um teste de 1 minuto não
  causam nenhuma mudança de volume persistente (no Linux, nenhuma mudança antes do SO; no Windows, revertida imediatamente pelo Core Audio).
- **SC-002**: Ao reconectar o headset, o estado escolhido é reaplicado em até 5 segundos.
- **SC-003**: Em 100% dos testes, desativar a funcionalidade restaura o funcionamento normal
  da roda sem reiniciar o headset.

## Assumptions

- Depende das features 001 (conexão) e 003 (volume).
- "Scroll" significa a roda de volume física do headset.
- Ainda não se sabe se o headset aceita desligar a roda por comando. O plano MUST começar investigando isso (princípio III da constituição). O modo alternativo (interceptar os giros da roda antes do sistema operacional, onde a plataforma permitir sem root/admin) cobre os ambientes suportados; plataformas ou sessões que não permitem interceptação sem privilégios elevados têm essa limitação declarada explicitamente (Princípio I da constituição).
- A história 2 (manter a escolha após reiniciar o computador) vale nos dois modos, já que o
  aplicativo reaplica a escolha ao abrir.
- A preferência é guardada localmente no computador do usuário.

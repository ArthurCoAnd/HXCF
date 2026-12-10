# Feature Specification: Modo do LED

**Feature Branch**: `004-led-mode`

**Created**: 2026-12-09

**Status**: Cancelada (2026-12-10) — o headset não informa nem aceita o modo do LED; ver [research.md](./research.md)

**Input**: User description: "Permitir configurar o modo do LED do HyperX Cloud Flight."

## Clarifications

### Session 2026-12-10

- Q: Enquanto o comando de LED não estiver verificado em hardware, como a troca de modo deve ser exposta? → A: Fica escondida; o aplicativo só exibe o modo. Um modo só aparece para escolha depois de documentado e verificado (FR-005).
- Q: Se o headset não informar o modo, o que exibir depois que o aplicativo aplicou um modo com sucesso? → A: O último modo aplicado com sucesso, até o headset reconectar, o aplicativo reabrir ou o headset informar outro modo; depois disso, "Desconhecido" (ou o modo informado).
- Q: O que conta como mudança "confirmada"? → A: Só a resposta/relato do headset com o novo modo em até 2 segundos. Escrita aceita pelo receptor não basta. Se o protocolo não tiver resposta, o modo não é liberado.
- Q: Onde fica o controle de modo do LED? → A: Só na janela principal, junto de bateria e volume, como seletor de 3 opções. A bandeja não tem controle de LED.
- Q: O que acontece com cliques enquanto uma mudança espera confirmação? → A: O controle fica travado até confirmar ou falhar (no máximo 2 segundos); cliques nesse intervalo são ignorados, sem fila.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Escolher o modo do LED (Priority: P1)

O usuário escolhe no aplicativo um dos modos de iluminação do headset (ligado fixo, pulsando
ou desligado) e o LED muda imediatamente.

**Why this priority**: é a configuração de LED pedida; desligar o LED também economiza
bateria.

**Independent Test**: selecionar "Desligado" e ver o LED do headset apagar; selecionar
"Pulsando" e ver o LED pulsar.

**Acceptance Scenarios**:

1. **Given** o headset conectado com LED fixo, **When** o usuário escolhe "Desligado",
   **Then** o LED apaga em até 2 segundos e o aplicativo mostra "Desligado" como modo atual.
2. **Given** o headset conectado com LED desligado, **When** o usuário escolhe "Pulsando",
   **Then** o LED começa a pulsar em até 2 segundos.

---

### User Story 2 - Ver o modo atual (Priority: P2)

Ao abrir o aplicativo, o usuário vê qual modo de LED está ativo no headset.

**Why this priority**: evita confusão, mas o usuário já consegue configurar com a história 1.

**Independent Test**: mudar o modo pelo botão do próprio headset, abrir o aplicativo e ver o
modo correspondente.

**Acceptance Scenarios**:

1. **Given** o headset com LED pulsando, **When** o usuário abre o aplicativo, **Then** o modo
   exibido é "Pulsando".
2. **Given** o headset não informa o modo atual, **When** o usuário abre o aplicativo, **Then**
   o aplicativo mostra "Desconhecido" em vez de um modo possivelmente errado.

---

### Edge Cases

- O headset desliga no meio da mudança: o aplicativo avisa que a mudança não foi confirmada e
  não tenta de novo sozinho.
- O usuário troca o modo pelo botão físico com o aplicativo aberto: o modo exibido é
  atualizado se o headset informar a mudança; senão o aplicativo continua mostrando o último
  modo que aplicou (limitação conhecida) até o headset reconectar ou o aplicativo reabrir.
- O headset ignora o comando: o aplicativo informa que o modo não pôde ser aplicado.
- O receptor aceita o comando, mas o headset não responde em 2 segundos: a mudança conta
  como falha (o receptor USB pode aceitar a escrita com o headset desligado).
- O usuário clica em outro modo enquanto uma mudança espera confirmação: o clique é
  ignorado; o controle fica travado até confirmar ou falhar.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Usuários MUST poder escolher entre os modos de LED suportados pelo headset:
  Ligado (fixo), Pulsando e Desligado.
- **FR-002**: O sistema MUST aplicar o modo escolhido ao headset e mostrar se a mudança foi
  confirmada ou falhou. A mudança só é confirmada quando o headset responde ou relata o novo
  modo em até 2 segundos; escrita aceita pelo receptor sem resposta do headset conta como
  falha.
- **FR-003**: O sistema MUST exibir o modo atual quando o headset o informar. Se não
  informar, MUST exibir o último modo aplicado com sucesso pelo aplicativo até o headset
  reconectar ou o aplicativo reabrir; fora disso, "Desconhecido".
- **FR-004**: O controle de LED MUST ficar desabilitado quando o headset não estiver conectado.
- **FR-005**: O sistema MUST oferecer somente modos cujo comando tenha sido verificado em
  hardware real e documentado; modos não verificados MUST NOT aparecer para o usuário.
  Enquanto nenhum modo estiver verificado, a feature só exibe o modo atual (história 2), sem
  controle de escolha nem flag experimental. Um modo cujo comando não tenha resposta do
  headset não é liberado, pois não atende FR-002.
- **FR-006**: O sistema MUST NOT reenviar automaticamente um comando de LED que falhou.
- **FR-007**: O controle de LED MUST ficar só na janela principal, junto de bateria e volume,
  como seletor com os modos liberados; o menu da bandeja não tem controle de LED.
- **FR-008**: Enquanto uma mudança espera confirmação, o controle MUST ficar travado (no
  máximo 2 segundos) e cliques nesse intervalo MUST ser ignorados, sem fila.

### Key Entities

- **Modo do LED**: um entre Ligado, Pulsando, Desligado ou Desconhecido; origem do valor
  exibido: informado pelo headset ou último aplicado pelo aplicativo (descartado ao
  reconectar ou reabrir).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A mudança de modo é visível no headset em até 2 segundos em 95% dos testes.
- **SC-002**: Em 100% dos testes de falha (headset desligado no meio), o aplicativo mostra
  falha em vez de sucesso.
- **SC-003**: Usuários conseguem trocar o modo do LED com no máximo 2 cliques a partir da
  janela principal.

## Assumptions

- Depende da feature 001 (detecção e conexão do headset).
- Os modos listados (Ligado, Pulsando, Desligado) são os que o headset oferece pelo botão
  físico. Ainda não foi confirmado se o headset aceita a troca de modo vinda do computador
  com resposta de confirmação. Sem comando verificado (com resposta do headset), esta
  feature entrega apenas a exibição do modo atual (história 2), ou é cancelada se nem a
  leitura for possível.
- Cor do LED não é configurável neste modelo e está fora do escopo.
- O modo escolhido não precisa ser lembrado pelo aplicativo; o headset mantém o próprio estado.

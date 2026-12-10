# Feature Specification: Modo do LED

**Feature Branch**: `004-led-mode`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Permitir configurar o modo do LED do HyperX Cloud Flight."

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
  atualizado se o headset informar a mudança; senão fica "Desconhecido".
- O headset ignora o comando: o aplicativo informa que o modo não pôde ser aplicado.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Usuários MUST poder escolher entre os modos de LED suportados pelo headset:
  Ligado (fixo), Pulsando e Desligado.
- **FR-002**: O sistema MUST aplicar o modo escolhido ao headset e mostrar se a mudança foi
  confirmada ou falhou.
- **FR-003**: O sistema MUST exibir o modo atual quando o headset o informar, e "Desconhecido"
  quando não informar.
- **FR-004**: O controle de LED MUST ficar desabilitado quando o headset não estiver conectado.
- **FR-005**: O sistema MUST oferecer somente modos cujo comando tenha sido verificado em
  hardware real e documentado; modos não verificados MUST NOT aparecer para o usuário.
- **FR-006**: O sistema MUST NOT reenviar automaticamente um comando de LED que falhou.

### Key Entities

- **Modo do LED**: um entre Ligado, Pulsando, Desligado ou Desconhecido.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A mudança de modo é visível no headset em até 2 segundos em 95% dos testes.
- **SC-002**: Em 100% dos testes de falha (headset desligado no meio), o aplicativo mostra
  falha em vez de sucesso.
- **SC-003**: Usuários conseguem trocar o modo do LED com no máximo 2 cliques a partir da tela
  principal.

## Assumptions

- Depende da feature 001 (detecção e conexão do headset).
- Os modos listados (Ligado, Pulsando, Desligado) são os que o headset oferece pelo botão
  físico. Ainda não foi confirmado se o headset aceita a troca de modo vinda do computador.
  Se não aceitar, esta feature se reduz a exibir o modo atual (história 2), ou é cancelada se
  nem isso for possível.
- Cor do LED não é configurável neste modelo e está fora do escopo.
- O modo escolhido não precisa ser lembrado pelo aplicativo; o headset mantém o próprio estado.

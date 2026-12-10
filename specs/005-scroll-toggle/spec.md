# Feature Specification: Habilitar/Desabilitar Scroll (Roda de Volume)

**Feature Branch**: `005-scroll-toggle`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Se possível, desabilitar ou habilitar o scroll do HyperX Cloud Flight."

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

- O aplicativo é fechado com o scroll desabilitado: no modo pelo headset, a roda continua
  desabilitada; no modo alternativo, a roda volta a funcionar, e o usuário já foi avisado.
- O aplicativo trava: a roda não pode ficar permanentemente inutilizável; reiniciar o headset
  ou o computador deve restaurar o comportamento normal.
- O controle de volume pelo aplicativo (feature 003) continua funcionando com o scroll
  desabilitado.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Usuários MUST poder habilitar e desabilitar o efeito da roda de volume do
  headset.
- **FR-002**: Com o scroll desabilitado, girar a roda MUST NOT alterar o volume do headset nem
  de nenhum outro dispositivo.
- **FR-003**: O sistema MUST lembrar a escolha do usuário e reaplicá-la quando o headset
  reconectar ou o aplicativo reiniciar.
- **FR-004**: A funcionalidade MUST ser marcada como experimental, ficar desligada por padrão
  e só aparecer após o usuário ativá-la nas configurações.
- **FR-005**: O scroll MUST voltar ao comportamento normal sempre que a funcionalidade for
  desativada, o aplicativo for desinstalado ou o headset for reiniciado sem o aplicativo.
- **FR-006**: O sistema MUST mostrar claramente o estado atual do scroll (habilitado ou
  desabilitado).
- **FR-007**: O sistema MUST desabilitar o scroll por comando ao headset quando esse comando
  existir e estiver verificado. Se não existir, MUST usar o modo alternativo: ignorar os giros
  da roda enquanto o aplicativo estiver aberto.
- **FR-008**: No modo alternativo, o sistema MUST informar ao usuário que a roda volta a
  funcionar quando o aplicativo é fechado.
- **FR-009**: O sistema MUST mostrar qual dos dois modos está em uso (pelo headset ou pelo
  aplicativo).

### Key Entities

- **Preferência de Scroll**: habilitado/desabilitado; funcionalidade experimental ativada
  (sim/não).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com o scroll desabilitado, 100% dos giros da roda em um teste de 1 minuto não
  causam nenhuma mudança de volume.
- **SC-002**: Ao reconectar o headset, o estado escolhido é reaplicado em até 5 segundos.
- **SC-003**: Em 100% dos testes, desativar a funcionalidade restaura o funcionamento normal
  da roda sem reiniciar o headset.

## Assumptions

- Depende das features 001 (conexão) e 003 (volume).
- "Scroll" significa a roda de volume física do headset.
- Ainda não se sabe se o headset aceita desligar a roda por comando. O plano MUST começar
  investigando isso (princípio III da constituição). O modo alternativo (o aplicativo ignora os
  giros da roda) garante a funcionalidade em qualquer caso.
- A história 2 (manter a escolha após reiniciar o computador) vale nos dois modos, já que o
  aplicativo reaplica a escolha ao abrir.
- A preferência é guardada localmente no computador do usuário.

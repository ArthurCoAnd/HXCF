# Feature Specification: Controle de Volume

**Feature Branch**: `003-volume-control`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Permitir configurar o volume do HyperX Cloud Flight."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver e ajustar o volume do headset (Priority: P1)

O usuário vê o volume atual do headset no aplicativo e o ajusta com um controle deslizante,
ouvindo a mudança imediatamente.

**Why this priority**: é a configuração mais usada no dia a dia e foi pedida explicitamente.

**Independent Test**: com áudio tocando no headset, mover o controle de volume de 50% para 20%
e perceber a redução; o valor exibido corresponde ao novo volume.

**Acceptance Scenarios**:

1. **Given** o headset conectado, **When** o usuário abre o aplicativo, **Then** o volume atual
   é exibido de 0% a 100%.
2. **Given** o volume em 50%, **When** o usuário ajusta para 20%, **Then** o som no headset
   diminui em até 1 segundo e o aplicativo mostra 20%.

---

### User Story 2 - Silenciar e reativar (Priority: P2)

O usuário silencia o áudio do headset com um clique e reativa depois, voltando ao volume
anterior.

**Why this priority**: ação rápida e comum, mas secundária ao ajuste de volume.

**Independent Test**: clicar em "Silenciar", confirmar que não há som; clicar em "Reativar" e
confirmar que o volume voltou ao valor anterior.

**Acceptance Scenarios**:

1. **Given** o volume em 60%, **When** o usuário silencia, **Then** o áudio para e o aplicativo
   mostra o estado "Silenciado".
2. **Given** o áudio silenciado, **When** o usuário reativa, **Then** o volume volta a 60%.

---

### User Story 3 - Manter sincronizado com a roda do headset (Priority: P3)

Quando o usuário gira a roda de volume física do headset, o valor exibido no aplicativo
acompanha a mudança.

**Why this priority**: evita que o aplicativo mostre um valor desatualizado, mas não impede o
uso das histórias 1 e 2.

**Independent Test**: com o aplicativo aberto, girar a roda do headset e ver o valor exibido
mudar na mesma direção.

**Acceptance Scenarios**:

1. **Given** o aplicativo mostrando 50%, **When** o usuário gira a roda para aumentar, **Then**
   o valor exibido aumenta em até 1 segundo.

---

### Edge Cases

- O headset é desligado enquanto o usuário arrasta o controle: o controle fica desabilitado e
  nenhuma mudança é aplicada.
- O usuário move o controle muito rápido: apenas o valor final precisa ser aplicado, sem fila
  de mudanças atrasadas.
- O volume é alterado por outro programa (ex.: mixer do sistema): o aplicativo reflete o novo
  valor.
- O scroll/roda do headset está desabilitado (feature 005): o ajuste pelo aplicativo continua
  funcionando.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O sistema MUST exibir o volume atual do headset como porcentagem (0–100%).
- **FR-002**: Usuários MUST poder ajustar o volume em passos de 1%.
- **FR-003**: Usuários MUST poder silenciar e reativar o áudio, e reativar MUST restaurar o
  volume anterior.
- **FR-004**: O sistema MUST refletir mudanças de volume feitas pela roda do headset ou por
  outros programas.
- **FR-005**: O controle de volume MUST ficar desabilitado quando o headset não estiver
  conectado.
- **FR-006**: O sistema MUST alterar apenas o volume do HyperX Cloud Flight, nunca o de outros
  dispositivos de áudio.
- **FR-007**: Alterar o volume MUST ser sempre uma ação explícita do usuário; o aplicativo
  MUST NOT mudar o volume sozinho ao abrir.

### Key Entities

- **Estado de Volume**: nível (0–100%), silenciado (sim/não) e último nível antes de silenciar.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Uma mudança de volume feita no aplicativo é ouvida no headset em até 1 segundo.
- **SC-002**: O valor exibido corresponde ao volume real com diferença máxima de 2 pontos
  percentuais.
- **SC-003**: Giros na roda do headset aparecem no aplicativo em até 1 segundo em 95% dos
  testes.
- **SC-004**: Em 100% dos testes, nenhum outro dispositivo de áudio tem o volume alterado.

## Assumptions

- Depende da feature 001 (detecção e conexão do headset).
- "Volume" significa o volume de saída de áudio do headset como dispositivo de som no sistema
  operacional. O Cloud Flight não tem um volume interno separado configurável por software;
  a roda física apenas envia comandos de aumentar/diminuir.
- Volume do microfone está fora do escopo desta feature.
- O aplicativo não precisa definir o headset como dispositivo de áudio padrão.

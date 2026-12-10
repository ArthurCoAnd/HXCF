# Feature Specification: Controle de Volume

**Feature Branch**: `003-volume-control`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Permitir configurar o volume do HyperX Cloud Flight."

## Clarifications

### Session 2026-12-10

- Q: Em quais estados de conexão (feature 001) o controle de volume deve ficar habilitado? → A: Somente quando o estado da feature 001 for "Conectado" e o dispositivo de áudio do Cloud Flight estiver disponível no sistema operacional.
- Q: Como o estado "Silenciado" deve se comportar em relação ao mixer do sistema operacional e ao mover o controle deslizante? → A: Usar o mudo nativo do sistema operacional (sincronizado com outros programas); mover o controle para > 0% enquanto silenciado reativa automaticamente o áudio no novo nível; ajustar para 0% não ativa o mudo automaticamente.
- Q: Ao arrastar o controle deslizante de volume, a mudança deve ser aplicada em tempo real durante o arraste ou somente ao soltar? → A: Em tempo real durante o arraste, com limitação de frequência e descarte de valores intermediários (sem fila), garantindo que o valor final ao soltar seja sempre aplicado.
- Q: Como o aplicativo deve reagir quando a saída de áudio do headset estiver indisponível no sistema operacional ou quando uma alteração de volume falhar? → A: Manter os demais controles ativos; desabilitar apenas o controle de volume com aviso acionável quando a saída de áudio estiver indisponível; em falha de escrita, reverter a UI ao último estado conhecido, exibir erro acionável e nunca repetir a escrita automaticamente.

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
3. **Given** o áudio silenciado, **When** o usuário move o controle deslizante para 35%, **Then**
   o áudio é reativado automaticamente em 35%.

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
- O usuário move o controle muito rápido: as mudanças são aplicadas em tempo real durante o
  arraste com limitação de frequência, descartando valores intermediários (sem fila de mudanças
  atrasadas) e garantindo que o valor final ao soltar seja sempre aplicado.
- O volume é alterado por outro programa (ex.: mixer do sistema): o aplicativo reflete o novo
  valor.
- O scroll/roda do headset está desabilitado (feature 005): o ajuste pelo aplicativo continua
  funcionando.
- A saída de áudio do headset está desabilitada ou indisponível no sistema operacional enquanto o
  headset está "Conectado": apenas o controle de volume fica desabilitado com aviso acionável
  (ex.: orientando verificar as configurações de som do sistema), e os demais recursos (bateria,
  LED) continuam funcionando normalmente.
- Falha ao aplicar mudança de volume ou de estado silenciado: a interface volta ao último estado
  conhecido, exibe uma mensagem de erro acionável e não repete a escrita automaticamente.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O sistema MUST exibir o volume atual do headset como porcentagem (0–100%).
- **FR-002**: Usuários MUST poder ajustar o volume em passos de 1%, com aplicação em tempo real
  durante o arraste (limitada por frequência e sem fila de valores intermediários, garantindo
  que o valor final ao soltar seja sempre aplicado).
- **FR-003**: Usuários MUST poder silenciar e reativar o áudio usando o estado de mudo nativo do
  sistema operacional, preservando o nível de volume para restaurá-lo ao reativar. Mover o
  controle deslizante para qualquer valor maior que 0% enquanto silenciado MUST reativar o áudio
  automaticamente no novo nível; ajustar o volume para 0% MUST NOT ativar o mudo automaticamente.
- **FR-004**: O sistema MUST refletir mudanças de volume e de estado silenciado feitas pela roda
  do headset ou por outros programas (como o mixer do sistema).
- **FR-005**: O controle de volume MUST ficar habilitado somente quando o estado de conexão
  (feature 001) for "Conectado" e o dispositivo de áudio do HyperX Cloud Flight estiver
  disponível no sistema operacional; em qualquer outro estado ("Headset desligado/fora de
  alcance", "Headset não encontrado", "Sem permissão", "Ocupado" ou saída de áudio desabilitada
  no sistema), o controle MUST ficar desabilitado.
- **FR-006**: O sistema MUST alterar apenas o volume do HyperX Cloud Flight, nunca o de outros
  dispositivos de áudio.
- **FR-007**: Alterar o volume MUST ser sempre uma ação explícita do usuário; o aplicativo
  MUST NOT mudar o volume sozinho ao abrir.
- **FR-008**: Quando a saída de áudio do headset estiver indisponível no sistema operacional, o
  sistema MUST desabilitar apenas o controle de volume com uma mensagem acionável, mantendo os
  demais controles funcionando. Em caso de falha ao aplicar uma mudança de volume ou de mudo, o
  sistema MUST manter/reverter para o último estado conhecido, exibir uma mensagem de erro
  acionável e MUST NOT repetir a escrita automaticamente.

### Key Entities

- **Estado de Volume**: nível (0–100%) e silenciado (sim/não), sincronizados diretamente com o
  nível e o estado de mudo nativos do dispositivo de áudio do headset no sistema operacional (o
  nível permanece preservado enquanto silenciado).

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

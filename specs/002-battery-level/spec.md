# Feature Specification: Nível de Bateria

**Feature Branch**: `002-battery-level`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Permitir ver o nível de bateria do HyperX Cloud Flight."

## Clarifications

### Session 2026-12-09

- Q: Com que frequência o aplicativo deve enviar a consulta de status ao headset para ler bateria e carregamento? → A: Uma consulta a cada 5 s enquanto o headset estiver conectado, sem repetição em caso de falha (as fontes S1/S3 só informam bateria em resposta à consulta `21 FF 05`). *(Na análise, a FR-002 passou a dizer "no máximo a cada 5 s", para um único ciclo compartilhado com a 001.)*
- Q: Como o aplicativo deve decidir que mostra "Carga completa", sendo que nenhuma das fontes tem um sinal explícito de carga completa? → A: Usar a regra da S1 (byte 3 = `0x10` com byte 4 ≤ 11) atrás de uma flag experimental, desligada por padrão até verificação em hardware; com a flag desligada, só "Carregando" é mostrado. *(O comportamento com a flag desligada foi substituído pela clarificação seguinte sobre o padrão "100%, sem carregar".)*
- Q: Contra o quê a precisão da porcentagem de bateria deve ser medida (SC-002)? → A: Critérios de comportamento, sem software de referência: sem carregar o valor nunca sobe; logo após carga completa mostra ≥ 95%; o headset não desliga por bateria antes de o valor chegar a ≤ 15%. *(O "nunca sobe" foi restringido a uma mesma conexão por uma clarificação abaixo.)*
- Q: O que deve liberar o aviso de bateria baixa para disparar de novo, e o aplicativo deve avisar quando já abre (ou o headset conecta) com a bateria em 15% ou menos? → A: O aviso só volta a valer quando o headset começa a carregar; ao abrir o app ou conectar o headset com bateria ≤ 15% e sem carregar, avisa uma vez. *(O rearme foi ampliado por uma clarificação abaixo: também quando o valor exibido chega a 20% ou mais.)*
- Q: Que regra deve impedir que a porcentagem exibida fique alternando entre valores vizinhos (ex.: 41% ↔ 42%)? → A: Sem carregar, o valor exibido só desce, e só depois de 2 leituras seguidas abaixo dele; ao conectar o headset ou parar de carregar, mostra a primeira leitura direto.
- Q: Com a flag experimental desligada (o padrão), o que o aplicativo deve mostrar quando o headset envia o padrão que as duas fontes leem como "100%, sem carregar" (byte 3 = `0x10` e byte 4 ≤ 11)? → A: Mostrar 100% sem rótulo (como descarregando); com a flag ligada, mostrar "Carga completa".
- Q: A regra "sem carregar, o valor exibido nunca sobe" (SC-002(a)) deve valer só dentro de uma mesma conexão, ou também quando o headset desliga e religa, ou uma resposta se perde? → A: Só dentro de uma mesma conexão; depois de reconectar ou de uma resposta perdida, a primeira leitura é mostrada direto, mesmo que seja maior.
- Q: Além de começar a carregar, o que mais deve rearmar o aviso de bateria baixa? → A: O valor exibido chegar a 20% ou mais (5 pontos acima do limite), o que cobre a carga feita com o headset desligado.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver a carga atual da bateria (Priority: P1)

O usuário abre o aplicativo e vê a porcentagem de bateria restante do headset.

**Why this priority**: o Cloud Flight não mostra o nível de bateria de forma precisa no próprio
headset; saber quanto resta é a principal razão para o aplicativo existir.

**Independent Test**: com o headset ligado, abrir o aplicativo e ver um valor de 0% a 100%
que atende aos critérios de SC-002.

**Acceptance Scenarios**:

1. **Given** o headset conectado, **When** o usuário abre o aplicativo, **Then** a bateria é
   exibida como porcentagem inteira entre 0% e 100%.
2. **Given** o headset desligado ou não encontrado, **When** o usuário abre o aplicativo,
   **Then** nenhum valor de bateria é exibido e o estado de conexão explica o motivo.

---

### User Story 2 - Saber se o headset está carregando (Priority: P2)

O usuário conecta o cabo de carga e o aplicativo indica que o headset está carregando; quando
a carga termina, mostra 100% (ou "Carga completa", com a flag experimental ligada).

**Why this priority**: evita que o usuário desconecte antes da hora ou deixe de carregar.

**Independent Test**: conectar o cabo de carga com o aplicativo aberto e ver o indicador
"Carregando" aparecer; desconectar e vê-lo sumir.

**Acceptance Scenarios**:

1. **Given** o headset conectado ao aplicativo, **When** o cabo de carga é conectado, **Then**
   o aplicativo mostra "Carregando" em até 10 segundos.
2. **Given** o headset carregando e a flag experimental de "Carga completa" ligada, **When** a
   carga chega ao máximo, **Then** o aplicativo mostra "Carga completa".
3. **Given** a flag experimental desligada (padrão), **When** o headset informa "100%, sem
   carregar" (byte 3 = `0x10` com byte 4 ≤ 11), **Then** o aplicativo mostra 100% sem rótulo
   de carga.

---

### User Story 3 - Ser avisado de bateria baixa (Priority: P3)

Quando a bateria cai abaixo de um limite, o usuário recebe um aviso visível mesmo sem estar
olhando o aplicativo.

**Why this priority**: útil, mas o valor principal já é entregue pelas histórias 1 e 2.

**Independent Test**: com bateria em 15% ou menos, verificar que um aviso do sistema operacional
é mostrado uma única vez.

**Acceptance Scenarios**:

1. **Given** a bateria em 16%, **When** ela cai para 15%, **Then** o usuário recebe um aviso de
   bateria baixa.
2. **Given** o aviso já mostrado, **When** a bateria cai para 14% ou a leitura oscila entre 15%
   e 16%, **Then** nenhum aviso novo é mostrado até o headset começar a carregar (ou o valor
   exibido chegar a 20% ou mais) e a bateria cair de novo para 15% ou menos.
3. **Given** a bateria em 12% e o headset sem carregar, **When** o usuário abre o aplicativo ou
   o headset conecta, **Then** o usuário recebe um aviso de bateria baixa uma única vez.

---

### Edge Cases

- Leituras oscilando entre dois valores vizinhos (ex.: 41% ↔ 42%): sem carregar, o valor
  exibido só desce, e só depois de 2 leituras seguidas abaixo dele (ver FR-008); uma leitura
  isolada mais baixa não altera a exibição.
- O headset é desligado durante a leitura: o último valor some e o estado vira "desligado", sem
  mostrar valor antigo como se fosse atual.
- Valor recebido fora da faixa esperada: é descartado e não é exibido.
- Durante a carga, o headset não informa a porcentagem (fontes S1/S3): o aplicativo mostra
  "Carregando" sem número em vez de um número incorreto.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O sistema MUST exibir o nível de bateria como porcentagem inteira (0–100%)
  sempre que o headset estiver conectado e informar a porcentagem (durante a carga, ver
  Edge Cases).
- **FR-002**: O sistema MUST atualizar o valor exibido automaticamente, enviando uma consulta de
  status no máximo a cada 5 segundos enquanto o headset estiver conectado (um único ciclo de
  consulta, compartilhado com a feature 001). Se uma consulta falhar ou ficar
  sem resposta, o sistema MUST NOT repeti-la antes do próximo ciclo.
- **FR-003**: O sistema MUST indicar "Carregando" quando o headset informar carga (tensão acima
  de 4107 mV, isto é, byte 3 = `0x10` com byte 4 ≥ 12; fonte S3). O padrão byte 3 = `0x10` com
  byte 4 ≤ 11 (lido pelas fontes S1 e S3 como "100%, sem carregar") MUST ser mostrado como 100%
  sem rótulo de carga. Mostrá-lo como "Carga completa" MUST ficar atrás de uma flag
  experimental, desligada por padrão até ser verificado em hardware real.
- **FR-004**: O sistema MUST emitir um aviso de bateria baixa uma vez por descarga: na primeira
  leitura ≤ 15% sem carregar, seja ao cruzar o limite, ao abrir o aplicativo ou ao conectar o
  headset. O aviso só volta a valer quando o headset começar a carregar ou quando o valor
  exibido chegar a 20% ou mais (por exemplo, depois de uma carga feita com o headset
  desligado); oscilações em torno do limite MUST NOT gerar novos avisos.
- **FR-005**: O sistema MUST permitir ao usuário desligar o aviso de bateria baixa.
- **FR-006**: O sistema MUST NOT exibir um valor de bateria quando o headset não estiver
  conectado.
- **FR-007**: A leitura de bateria MUST enviar ao headset apenas a consulta de status documentada
  (`21 FF 05`, a mesma da feature 001, FR-008) e MUST NOT enviar nenhuma escrita que altere
  configurações do headset.
- **FR-008**: Durante uma mesma conexão, enquanto o headset não estiver carregando, o valor
  exibido MUST NOT aumentar e MUST
  diminuir somente depois de 2 leituras consecutivas abaixo dele (passando a mostrar a mais
  recente). Ao conectar o headset (inclusive depois de uma resposta perdida) ou ao parar de
  carregar, a primeira leitura válida MUST ser exibida diretamente, mesmo que seja maior.

### Key Entities

- **Bateria**: porcentagem exibida (0–100, ausente durante a carga) e estado de carga
  (descarregando, carregando, completo — este só com a flag experimental ligada).
- **Preferências**: aviso de bateria baixa ligado/desligado e flag experimental de "Carga
  completa", guardados localmente.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: O usuário vê o nível de bateria em até 3 segundos após abrir o aplicativo com o
  headset ligado.
- **SC-002**: Em testes de descarga e carga completas, em Windows e Linux: (a) durante uma mesma
  conexão e enquanto o headset não está carregando, o valor exibido nunca aumenta (depois de
  reconectar ou de uma resposta perdida, a primeira leitura pode ser maior); (b) logo após uma carga completa (cabo
  removido), o valor exibido é ≥ 95%; (c) o headset não desliga por falta de bateria antes de o
  valor exibido chegar a 15% ou menos.
- **SC-003**: O indicador "Carregando" aparece em até 10 segundos após conectar o cabo em 100%
  dos testes.
- **SC-004**: Em uma descarga completa, o aviso de bateria baixa aparece exatamente uma vez.

## Assumptions

- Depende da feature 001 (detecção e conexão do headset).
- O limite de bateria baixa padrão é 15%; tornar o limite configurável fica para depois.
- O aviso usa o mecanismo de notificação nativo do sistema operacional.
- A preferência de aviso é guardada localmente no computador do usuário.

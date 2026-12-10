# Feature Specification: Detecção e Conexão do Headset

**Feature Branch**: `001-device-connection`

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Aplicativo para ver informações e configurar o HyperX Cloud Flight, em Windows e Linux. Base para ver bateria, configurar volume, LED e scroll."

## Clarifications

### Session 2026-12-09

- Q: "Ocupado" deve ser um quinto estado de conexão visível ao usuário? → A: Sim; são 5 estados, e "Ocupado" tem mensagem própria pedindo para fechar o outro programa.
- Q: O aplicativo pode enviar a consulta de status documentada (não altera configurações) para saber se o headset está ligado? → A: Sim; apenas consultas de status, uma por conexão/evento de ligar, nunca repetidas após falha.
- Q: Se o receptor não avisar quando o headset sai de alcance, o aplicativo pode repetir a consulta de status periodicamente enquanto "Conectado"? → A: Sim, a cada 4 s enquanto "Conectado", somente se o teste em hardware mostrar que é necessário.
- Q: Com dois receptores conectados, qual o aplicativo usa? → A: Mantém o receptor já em uso enquanto conectado; ao iniciar, prefere o que tem headset respondendo; se nenhum ou ambos, qualquer um; sempre avisa que há mais de um.
- Q: O HXCF deve iniciar automaticamente com o login do usuário? → A: Opcional, desligado por padrão, com uma opção "Iniciar com o sistema" na janela, configurada por usuário sem privilégios de administrador.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Ver se o headset está conectado (Priority: P1)

O usuário abre o aplicativo e vê imediatamente se o HyperX Cloud Flight foi encontrado: se o
receptor USB está conectado e se o headset está ligado e pareado com ele.

**Why this priority**: todas as outras funções (bateria, volume, LED, scroll) dependem de o
aplicativo encontrar o dispositivo. Sem isso, nada mais funciona.

**Independent Test**: com o receptor conectado e o headset ligado, abrir o aplicativo e ver o
estado "Conectado"; desligar o headset e ver o estado mudar para "Headset desligado".

**Acceptance Scenarios**:

1. **Given** o receptor USB conectado e o headset ligado, **When** o usuário abre o aplicativo,
   **Then** o aplicativo mostra "Conectado" e o nome do dispositivo.
2. **Given** o receptor USB conectado e o headset desligado, **When** o usuário abre o
   aplicativo, **Then** o aplicativo mostra que o receptor foi encontrado mas o headset está
   desligado ou fora de alcance.
3. **Given** nenhum receptor conectado, **When** o usuário abre o aplicativo, **Then** o
   aplicativo mostra "Headset não encontrado" com orientação para conectar o receptor USB.

---

### User Story 2 - Reagir a conexão e desconexão em tempo real (Priority: P2)

Com o aplicativo aberto, o usuário liga/desliga o headset ou conecta/desconecta o receptor, e o
estado exibido se atualiza sozinho, sem reiniciar o aplicativo.

**Why this priority**: o headset é sem fio e é ligado/desligado com frequência; exigir reinício
do aplicativo tornaria a experiência ruim.

**Independent Test**: com o aplicativo aberto, desconectar e reconectar o receptor e verificar
que o estado muda nas duas direções sem ação do usuário.

**Acceptance Scenarios**:

1. **Given** o aplicativo aberto mostrando "Conectado", **When** o usuário desliga o headset,
   **Then** o estado muda para "Headset desligado" em até 5 segundos.
2. **Given** o aplicativo aberto mostrando "Headset não encontrado", **When** o usuário conecta
   o receptor e liga o headset, **Then** o estado muda para "Conectado" em até 5 segundos.

---

### User Story 3 - Entender problemas de permissão (Priority: P3)

No Linux, se o usuário não tiver permissão para acessar o dispositivo, o aplicativo explica o
problema e como resolvê-lo, em vez de apenas dizer que o headset não foi encontrado.

**Why this priority**: é a causa mais comum de falha no Linux; uma mensagem clara evita que o
usuário desista do aplicativo.

**Independent Test**: no Linux, sem a regra de acesso instalada, abrir o aplicativo e ver a
mensagem de permissão com a instrução de correção.

**Acceptance Scenarios**:

1. **Given** o receptor conectado e o usuário sem permissão de acesso ao dispositivo, **When**
   o aplicativo tenta conectar, **Then** mostra "Sem permissão para acessar o headset" e indica
   o passo documentado para conceder acesso sem executar como administrador.

---

### Edge Cases

- Dois receptores HyperX Cloud Flight conectados ao mesmo tempo: o aplicativo continua usando o
  receptor já em uso enquanto ele estiver conectado; ao iniciar, prefere o receptor cujo headset
  responde à consulta de status (se nenhum ou ambos responderem, usa qualquer um). Em todos os
  casos informa que há mais de um receptor.
- O receptor é removido no meio de uma operação (ex.: mudança de LED): a operação é cancelada,
  o usuário é avisado e nada é repetido automaticamente.
- Outro programa (ex.: software oficial) está usando o dispositivo: o aplicativo informa que o
  dispositivo está ocupado.
- Um headset HyperX de outro modelo está conectado: não é tratado como Cloud Flight.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: O sistema MUST detectar automaticamente o receptor do HyperX Cloud Flight
  conectado ao computador, sem configuração manual.
- **FR-002**: O sistema MUST distinguir e exibir cinco estados: "Conectado", "Headset
  desligado/fora de alcance", "Headset não encontrado", "Sem permissão" e "Ocupado" (outro
  programa está usando o receptor; a mensagem indica fechar esse programa).
- **FR-003**: O sistema MUST atualizar o estado de conexão automaticamente quando o receptor
  for conectado/removido ou o headset for ligado/desligado.
- **FR-004**: O sistema MUST funcionar em Windows e Linux com o mesmo comportamento visível.
- **FR-005**: O sistema MUST funcionar sem privilégios de administrador em ambas as
  plataformas (no Linux, após o passo de permissão documentado).
- **FR-006**: O sistema MUST reconhecer apenas os modelos/variantes suportados do HyperX
  Cloud Flight e ignorar outros dispositivos.
- **FR-007**: Todas as mensagens de erro MUST indicar uma ação que o usuário pode tomar.
- **FR-008**: O sistema MUST NOT enviar nenhum comando de alteração ao headset apenas por
  detectá-lo; a detecção é somente leitura. É permitido enviar a consulta de status documentada
  (que não altera nenhuma configuração) no máximo uma vez por conexão do receptor ou evento de
  headset ligado, sem repeti-la após falha. Exceção: se o receptor não avisar quando o headset
  sai de alcance (verificado em hardware), o sistema MAY enviar essa consulta a cada 4 s
  enquanto o estado for "Conectado"; sem resposta, o estado passa a "Headset
  desligado/fora de alcance".
- **FR-009**: O sistema MUST oferecer uma opção "Iniciar com o sistema", desligada por padrão,
  que faz o aplicativo abrir automaticamente no login do usuário em Windows e Linux. Ativar ou
  desativar a opção MUST NOT exigir privilégios de administrador e a escolha MUST persistir
  entre reinícios.

### Key Entities

- **Dispositivo**: o headset HyperX Cloud Flight junto com seu receptor USB; tem um modelo/
  variante, um estado de conexão e um identificador para diferenciar múltiplas unidades.
- **Estado de Conexão**: um entre Conectado, Desligado/Fora de alcance, Não encontrado, Sem
  permissão, Ocupado.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Com o headset ligado, o usuário vê "Conectado" em até 2 segundos após abrir o
  aplicativo.
- **SC-002**: Mudanças de conexão (ligar, desligar, sair de alcance, conectar, remover receptor) aparecem na
  tela em até 5 segundos em 100% das tentativas de teste.
- **SC-003**: Em Linux sem permissão configurada, 100% das execuções mostram a mensagem de
  permissão em vez de "não encontrado".
- **SC-004**: O mesmo roteiro de testes manuais passa em Windows e Linux sem diferenças de
  resultado.

## Assumptions

- O aplicativo é de uso individual em um computador pessoal; não há contas nem rede.
- O headset se comunica com o computador apenas pelo receptor USB sem fio (uso com cabo USB
  como placa de som não é escopo desta feature).
- Suporte a outros modelos HyperX está fora do escopo.
- A interface é um aplicativo residente com ícone na bandeja e uma janela de status (decidido
  no plano); esta spec descreve apenas o que o usuário vê e quando.

# Data Model: Controle de Volume (`003-volume-control`)

**Date**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

## Entidades de Domínio (`hxcf-nucleo`)

### `NivelVolume`

Representa a porcentagem de volume de saída do headset (FR-001, FR-002).

| Campo / Invariante | Tipo | Regra |
|---|---|---|
| valor interno | `u8` | Sempre no intervalo `0..=100` |

**Operações e validações**:
- `NivelVolume::novo(valor: u8) -> Option<Self>`: retorna `Some` apenas para `0..=100`.
- `NivelVolume::limitar(valor: u8) -> Self`: limita valores acima de `100` para `100`.
- `NivelVolume::de_fracao(fracao: f32) -> Self`: converte `0.0..=1.0` com arredondamento ao inteiro mais próximo e clamp em `0..=100`.
- `valor(&self) -> u8`: devolve `0..=100`.
- `fracao(&self) -> f32`: devolve `0.0..=1.0`.
- `ajustar(&self, delta: i8) -> Self`: soma/subtrai com saturação em `0..=100` (usado para passos de ±1% pelas setas e ±10% por Page Up / Page Down).

---

### `EstadoVolume`

Fotografia do estado de volume do headset sincronizado com o mixer nativo do sistema operacional (FR-001, FR-003, FR-004).

| Campo | Tipo | Descrição |
|---|---|---|
| `nivel` | `NivelVolume` | Nível de volume (0–100%), preservado pelo SO mesmo quando silenciado |
| `silenciado` | `bool` | Estado de mudo nativo do dispositivo no SO |

**Transições de domínio puras (FR-003)**:

1. **Ajustar nível (`aplicar_nivel(self, novo: NivelVolume) -> Self`)**:
   - Se `self.silenciado == true` e `novo.valor() > 0` → `EstadoVolume { nivel: novo, silenciado: false }` (reativa automaticamente no novo nível).
   - Caso contrário (`!self.silenciado` ou `novo.valor() == 0`) → `EstadoVolume { nivel: novo, silenciado: self.silenciado }` (ajustar para 0% não ativa o mudo automaticamente).
2. **Alternar silenciar (`alternar_silenciado(self) -> Self`)**:
   - `EstadoVolume { nivel: self.nivel, silenciado: !self.silenciado }` (preserva `nivel` para restauração ao reativar).

---

### `ErroAudio`

Erros tipados do subsistema de áudio do sistema operacional (Constituição II e III, FR-008).

| Variante | Quando ocorre | Ação na UI |
|---|---|---|
| `Indisponivel` | Saída de áudio do Cloud Flight não encontrada, desabilitada no SO ou serviço de áudio indisponível | Desabilitar apenas o controle de volume com aviso acionável; manter bateria/conexão ativos |
| `FalhaLeitura(String)` | Erro ao consultar volume/mudo no SO | Manter último estado conhecido (ou `"—"` se não houve leitura); exibir aviso acionável |
| `FalhaEscrita(String)` | Erro ao aplicar volume ou mudo no SO | Reverter controle para o último estado conhecido, exibir erro acionável, não repetir escrita |

---

### `EventoAudio`

Eventos emitidos pelo `MonitorVolume` para o aplicativo.

| Variante | Significado |
|---|---|
| `Atualizado(EstadoVolume)` | Leitura inicial, confirmação de escrita ou mudança externa (roda física / outro programa) |
| `Indisponivel` | Headset está `Conectado` no HID, mas a saída de áudio não está disponível no SO |
| `Desabilitado` | Headset não está `Conectado` (feature 001); controle de volume deve ficar desabilitado sem erro de áudio |
| `Erro(ErroAudio)` | Falha pontual de leitura ou escrita (UI mantém último estado conhecido e exibe erro acionável) |

---

### `ControladorArraste`

Máquina de estados pura para limitar a frequência de escrita durante o arraste do slider sem fila de valores intermediários (FR-002, Edge Case).

| Campo | Tipo | Descrição |
|---|---|---|
| `intervalo` | `Duration` | Intervalo mínimo entre envios durante o arraste (padrão: `50 ms`) |
| `ultimo_enviado` | `Option<(NivelVolume, Instant)>` | Último nível efetivamente enviado e instante do envio |
| `pendente` | `Option<NivelVolume>` | Último valor arrastado ainda não enviado (sobrescrito a cada movimento; nunca enfileirado) |

**Transições**:
- `ao_arrastar(nivel, agora) -> Option<NivelVolume>`:
  - Se já foi enviado o mesmo `nivel` e não há pendente diferente → `None`.
  - Se não há `ultimo_enviado` ou `agora - ultimo >= intervalo` → registra `ultimo_enviado = Some((nivel, agora))`, limpa `pendente`, retorna `Some(nivel)`.
  - Caso contrário → `pendente = Some(nivel)`, retorna `None`.
- `ao_soltar(agora) -> Option<NivelVolume>`:
  - Consome `pendente`; se existir e diferir do último enviado, atualiza `ultimo_enviado` e retorna `Some(nivel)`.
- `cancelar()`:
  - Limpa `pendente` sem emitir envio (usado se o headset desconectar durante o arraste).

---

## Diagrama de Estados do Controle de Volume

```text
[Desabilitado]  <---(001 != Conectado)--->  [Conectado]
                                               |
                           +-------------------+-------------------+
                           | (saída de áudio OK)                   | (saída indisponível)
                           v                                       v
                     [Ativo: EstadoVolume]                 [Indisponivel]
                      |   ^                                (aviso acionável;
     (ação usuário)   |   | (ok / evento externo /          outros cartões OK)
                      v   |  falha -> reverte)
                 [Aplicando no SO]
```

## Relacionamento com Outras Features

- **Feature 001 (`EstadoConexao`)**: o aplicativo observa `Retrato.estado` e informa ao `MonitorVolume` se o headset está `Conectado` (`true`) ou em qualquer outro estado (`false`).
- **Feature 002 (`Bateria`)**: independente; falhas ou indisponibilidade do subsistema de áudio não interrompem a leitura de bateria nem a detecção HID.
- **Feature 005 (`Scroll`)**: desabilitar a roda física não afeta `ControleAudio`, pois o ajuste pelo aplicativo atua diretamente no endpoint de áudio do SO.

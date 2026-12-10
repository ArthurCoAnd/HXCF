# Contrato: API pública de `hxcf-nucleo` (conexão)

**Feature**: `001-device-connection`. Tipos detalhados em [data-model.md](../data-model.md).
A feature 002 acrescenta bateria a esta API (`Retrato::bateria`,
`ConfigMonitor::carga_completa_experimental`): ver
[002/contracts/core-api.md](../../002-battery-level/contracts/core-api.md).

A UI (`hxcf-aplicativo`) MUST usar somente o que está listado aqui (Princípio II). Assinaturas são o
contrato; nomes internos podem mudar.

## Tipos públicos

```rust
pub enum Modelo { CloudFlightAntigo, CloudFlightNovo }
impl Modelo {
    pub fn de_ids(vid: u16, pid: u16) -> Option<Modelo>;
    pub fn nome(&self) -> &'static str; // "HyperX Cloud Flight"
}

pub struct DispositivoId(/* opaco */);
impl DispositivoId { pub fn como_texto(&self) -> &str; } // para logs e testes
pub struct Dispositivo { pub id: DispositivoId, pub modelo: Modelo, /* campos internos privados */ }

pub enum EstadoConexao {
    NaoEncontrado,
    SemPermissao(Dispositivo),
    Ocupado(Dispositivo),
    HeadsetDesligado(Dispositivo),
    Conectado(Dispositivo),
}

pub struct Retrato { pub estado: EstadoConexao, pub receptores_extras: usize }

#[derive(thiserror::Error)]
pub enum ErroDispositivo { PermissaoNegada { .. }, Ocupado { .. }, Desconectado, Hid(String) }

pub enum EventoConexao { Estado(Retrato), Aviso(ErroDispositivo) }
```

## Transporte (trait para mock — Princípio IV)

```rust
pub trait Transporte: Send + 'static {
    /// Lista coleções HID presentes (somente leitura).
    fn enumerar(&mut self) -> Result<Vec<EntradaHid>, ErroDispositivo>;
    /// Abre uma coleção; mapeia PermissionDenied/ocupado para erros tipados.
    /// `caminho` vem de `EntradaHid::caminho`.
    fn abrir(&mut self, caminho: &str) -> Result<Box<dyn Canal>, ErroDispositivo>;
}

pub trait Canal: Send {
    fn escrever(&mut self, relatorio: &[u8]) -> Result<(), ErroDispositivo>;
    /// Ok(None) em timeout.
    fn ler(&mut self, tempo_limite: std::time::Duration) -> Result<Option<Vec<u8>>, ErroDispositivo>;
}

pub struct EntradaHid { pub vid: u16, pub pid: u16, pub pagina_uso: u16, pub uso: u16,
                        pub numero_serie: Option<String>, pub caminho: String }

pub struct TransporteHidapi { /* privado: HidApi */ } // implementação real (hidapi + checagem de permissão Linux)
impl TransporteHidapi { pub fn novo() -> Result<Self, ErroDispositivo>; }
```

`Canal::escrever` só é chamado pelo núcleo com `protocolo::CONSULTA_STATUS` nesta feature.

## Monitor

```rust
pub struct Monitor { /* thread + canal */ }
impl Monitor {
    /// Inicia a thread de monitoramento. Enumera imediatamente (sem esperar o polling),
    /// emite um `EventoConexao::Estado` inicial em até 2 s (SC-001) e depois apenas mudanças.
    pub fn iniciar<T: Transporte>(transporte: T, config: ConfigMonitor) -> Monitor;
    /// O estado atual é o último `EventoConexao::Estado` recebido (não há consulta síncrona).
    pub fn eventos(&self) -> &std::sync::mpsc::Receiver<EventoConexao>;
    /// Para a thread e fecha os dispositivos.
    pub fn parar(self);
}

pub struct ConfigMonitor {
    pub intervalo_varredura: Duration,   // padrão 1 s (R6)
    pub tempo_limite_consulta: Duration,    // padrão 1 s (R5)
    /// Consulta de status periódica enquanto `Conectado` (exceção de FR-008).
    /// Padrão `None`; `Some(4 s)` se o hardware não avisar a perda de alcance (R5).
    pub intervalo_consulta_periodica: Option<Duration>,
}
```

## Garantias

1. Sem dispositivo, sem permissão ou ocupado: nenhuma escrita é feita.
2. Escritas: apenas `CONSULTA_STATUS`, no máximo uma por abertura de receptor (inclusive cada
   candidato na escolha do receptor ativo), por evento `64 01` ou, se
   `intervalo_consulta_periodica` estiver ativo, por ciclo em `Conectado`; nunca reenviada após
   falha (FR-008, Princípio III).
3. Receptor ativo: mantido enquanto enumerado; ao escolher, prefere o que tiver headset
   respondendo; o `Retrato` sempre descreve o receptor ativo (research R14).
4. Mudança de receptor ou liga/desliga refletida em ≤ 2 s (polling + timeout); perda de
   alcance em ≤ 5 s com a consulta periódica ativa — dentro de SC-002 (5 s).
5. Nenhuma função pública entra em pânico por erro de I/O.

# Contrato: acréscimos à API pública de `hxcf-nucleo` (bateria)

**Feature**: `002-battery-level`. Estende o
[contrato da 001](../../001-device-connection/contracts/core-api.md). Tipos detalhados em
[data-model.md](../data-model.md).

A UI MUST usar somente o que está listado aqui e no contrato da 001 (Princípio II). Milivolts,
bytes e o filtro não são públicos.

## Tipos públicos novos

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NivelBateria(/* u8 privado, 0..=100 */);
impl NivelBateria {
    pub fn novo(valor: u8) -> Option<NivelBateria>; // > 100 → None
    pub fn valor(&self) -> u8;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoCarga { Descarregando, Carregando, Completo }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bateria {
    pub nivel: Option<NivelBateria>, // já filtrado (FR-008); None ao carregar
    pub carga: EstadoCarga,
}
```

## Tipos alterados

```rust
pub struct Retrato {
    pub estado: EstadoConexao,
    pub receptores_extras: usize,
    /// Some só em `Conectado` e após a primeira leitura válida (FR-006).
    pub bateria: Option<Bateria>,
}

pub struct ConfigMonitor {
    pub intervalo_varredura: Duration,
    pub tempo_limite_consulta: Duration,
    pub intervalo_consulta_periodica: Option<Duration>, // o app usa Some(5 s)
    /// Liga `EstadoCarga::Completo` (FR-003). Padrão `false`.
    pub carga_completa_experimental: bool,
}
```

`ConfigMonitor::default()` mantém `intervalo_consulta_periodica = None` e passa a ter
`carga_completa_experimental = false`.

## Garantias (acrescentam-se às da 001)

1. Nenhuma escrita nova: a bateria vem só das respostas à `CONSULTA_STATUS` que a 001 já envia,
   mais uma por ciclo de `intervalo_consulta_periodica` em `Conectado`. Nada é reenviado após
   falha (FR-002, FR-007).
2. `Retrato::bateria` é `None` sempre que `estado` não é `Conectado` (FR-006).
3. O `nivel` entregue nunca sobe enquanto `carga = Descarregando`, e só desce depois de 2
   leituras seguidas abaixo dele (FR-008). Depois de reconectar ou de terminar a carga, a
   primeira leitura é entregue direto.
4. Leituras fora da faixa (research R4) são descartadas sem mudar `bateria` nem `estado`.
5. Com `carga_completa_experimental = false`, `EstadoCarga::Completo` nunca é emitido.
6. A conversão de tensão roda em `f64`, e os vetores de [research R2](../research.md#r2-conversão-de-milivolts-para-porcentagem)
   são testes unitários.

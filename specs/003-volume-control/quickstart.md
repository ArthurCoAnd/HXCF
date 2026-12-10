# Quickstart: Validação de Controle de Volume (`003-volume-control`)

Guia de verificação ponta a ponta da feature `003-volume-control` (sem hardware e em hardware
real, em Windows e Linux).

## Pré-requisitos

- Rust `stable` com `rustfmt` e `clippy`.
- **Linux**: pacotes de build incluindo `libpulse-dev` (além dos pacotes da 001/002:
  `libudev-dev libgtk-3-dev libxdo-dev libayatana-appindicator3-dev`) e servidor de áudio ativo
  (PipeWire com `pipewire-pulse`, ou PulseAudio).
- **Windows**: Windows 10/11 (sem privilégios de administrador e sem drivers extras).

## 1. Validação Automatizada (sem hardware)

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

**Resultado esperado**:
- Zero avisos de `fmt` e `clippy`.
- Todos os testes unitários e de integração passam sem o headset conectado, cobrindo:
  - `NivelVolume` e `EstadoVolume` (clamping `0..=100`, regra FR-003 de auto-reativar ao mover > 0%, `0%` sem ativar mudo).
  - `ControladorArraste` (limitação de frequência de 50 ms, descarte de intermediários sem fila, envio do valor final ao soltar, descarte ao cancelar/desconectar).
  - Parsers de identificação exclusiva do HyperX Cloud Flight (`VID 0x0951` + `PID 0x16C4`/`0x1723`) para Windows (`IDeviceTopology`) e Linux (`proplist`), rejeitando outros dispositivos HyperX e outros fabricantes (FR-006).
  - `MonitorVolume` com `ControleAudioSimulado`: somente leitura ao conectar (FR-007), sincronia de mudanças externas (FR-004), desabilitação fora de `Conectado` (FR-005), saída indisponível e reversão sem retry em falha de escrita (FR-008).

## 2. Roteiro de Validação Manual em Hardware Real (Windows e Linux)

Execute o aplicativo com o receptor USB conectado e áudio tocando no HyperX Cloud Flight:

```powershell
cargo run -p hxcf-aplicativo
```

1. **Abertura somente leitura (FR-001, FR-007, SC-002)**:
   - Antes de abrir o HXCF, ajuste o volume do Cloud Flight no mixer do sistema para `50%`.
   - Abra o HXCF e confirme que o cartão **Volume** mostra `50%` (diferença ≤ 2 pp) sem alterar o
     som sozinho.
2. **Ajuste pelo slider e teclado (US1, FR-002, SC-001)**:
   - Arraste o controle de `50%` para `20%` ouvindo a redução imediatamente (≤ 1 s).
   - Mova rapidamente de um lado para o outro e solte em `40%`: o volume final estabiliza em
     `40%` sem fila de mudanças atrasadas.
   - Com foco no slider, teste `ArrowRight`/`ArrowLeft` (±1%) e `PageUp`/`PageDown` (±10%).
3. **Silenciar, reativar e mover silenciado (US2, FR-003)**:
   - Com volume em `60%`, clique no botão de silenciar: o som para, o mixer do SO marca mudo e o
     cartão exibe `"Silenciado"`.
   - Clique em reativar: o som volta exatamente para `60%`.
   - Silencie novamente e arraste o slider para `35%`: o som é reativado automaticamente em `35%`.
   - Arraste para `0%`: o volume fica em `0%`, sem ativar o estado `"Silenciado"`.
4. **Sincronia com a roda física e mixer do sistema (US3, FR-004, SC-003)**:
   - Gire a roda física do headset para cima e para baixo: o valor exibido acompanha em ≤ 1 s.
   - Altere o volume e o mudo pelo mixer do sistema operacional: o HXCF reflete ambas as mudanças
     em ≤ 1 s.
5. **Isolamento de outros dispositivos (FR-006, SC-004)**:
   - Com outro dispositivo de áudio ativo (ex.: caixas de som ou monitor HDMI), ajuste o volume
     pelo HXCF e verifique no mixer do SO que o outro dispositivo permanece intacto.
6. **Estados desconectado e saída de áudio desabilitada (FR-005, FR-008)**:
   - Desligue o headset: o cartão **Volume** fica desabilitado (opacidade 40%, `"—"`).
   - Com o headset ligado (`Conectado`), desabilite a saída de áudio do Cloud Flight nas
     configurações de som do SO: apenas o cartão **Volume** fica desabilitado com aviso acionável,
     enquanto **Conexão** e **Bateria** continuam funcionando.

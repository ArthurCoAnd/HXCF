# Contract: Interface do Cartão de Volume (`hxcf-aplicativo`)

Especificação visual e comportamental do cartão de volume em `janela.rs` e `mensagens.rs`,
seguindo o [DESIGN.md](../../../DESIGN.md) (§6.1, §6.2, §6.4, §6.7, §8) e a [spec.md](../spec.md).

## Posição na Janela (`DESIGN.md §6.1`)

Ordem fixa dos cartões na coluna única da janela:
1. **Conexão** (`001`)
2. **Bateria** (`002`)
3. **Volume** (`003`) ← *novo*
4. *(Iniciar com o sistema — bloco de preferência no rodapé)*

## Anatomia do Cartão (`DESIGN.md §6.4`)

- **Título**: `"Volume"` em `TEXTO_SUBTITULO` (15px, peso 600, `COR_TEXTO`).
- **Linha principal (horizontal, centralizada verticalmente)**:
  1. **Botão de silenciar (à esquerda)**:
     - Área de toque/clique mínima `40×40px` (`DESIGN.md §6.7`).
     - Ícone/estado claro: som ativo (`COR_TEXTO`) vs silenciado (`COR_TEXTO_DESABILITADO`), com tooltip/nome acessível em português: `"Silenciar áudio"` / `"Reativar áudio"`.
  2. **Slider horizontal (centro, ocupa largura restante)**:
     - Faixa: `0..=100`, passo de `1%`.
     - Trilha: altura `6px`, fundo `COR_BORDA_VIDRO`.
     - Parte preenchida: `COR_PRIMARIA_FORTE` (`VERMELHO_500`) quando ativo; `COR_TEXTO_DESABILITADO` quando silenciado.
     - Alça circular: `20px` de diâmetro em `COR_VIDRO_ELEVADO` com borda `COR_PRIMARIA` (ou `COR_TEXTO_DESABILITADO` quando silenciado/desabilitado).
     - Foco visível: anel `2px` `VERMELHO_A200` com `2px` de afastamento (`DESIGN.md §8`).
     - Nome acessível em português: `"Volume do headset"`.
     - Teclado (com foco no slider):
       - `ArrowLeft` / `ArrowDown`: −1%
       - `ArrowRight` / `ArrowUp`: +1%
       - `PageDown`: −10%
       - `PageUp`: +10%
       - `Home`: 0%, `End`: 100%
  3. **Valor numérico (à direita)**:
     - Largura fixa suficiente para `"100%"` com algarismos tabulares (`DESIGN.md §4`), evitando que o slider "pule" ao mudar de `9%` para `10%` ou `100%`.
     - Exibe `"60%"` quando há leitura; `"—"` quando desabilitado ou sem leitura.
- **Indicador textual de mudo (`DESIGN.md §8`, US2)**:
  - Quando `silenciado == true`, exibe o rótulo `"Silenciado"` em `TEXTO_LEGENDA` (`COR_TEXTO_SECUNDARIO`) logo abaixo da linha do slider (estado nunca indicado só por cor).

## Estados Visuais e Interação

| Condição | Estado do cartão | Comportamento |
|---|---|---|
| `001 != Conectado` | Desabilitado (`opacidade 40%`, `DESIGN.md §6.2`), exibe `"—"` | Não responde a mouse nem teclado; cancela qualquer arraste pendente (`ControladorArraste::cancelar()`); nenhum erro de áudio exibido |
| `001 == Conectado` e saída de áudio indisponível | Desabilitado (`opacidade 40%`), exibe `"—"` | Exibe legenda acionável em `COR_AVISO`: `"Saída de áudio do headset indisponível — verifique as configurações de som do sistema."` |
| `001 == Conectado` e saída de áudio ativa | Habilitado | Arraste aplica em tempo real via `ControladorArraste` (50 ms, sem fila) e garante envio final ao soltar; clique/teclado aplica imediatamente |
| Falha de leitura ou escrita (`ErroAudio`) | Habilitado (mantém último estado conhecido) | Reverte visualmente o slider/botão ao último estado conhecido e exibe legenda acionável em `COR_ERRO` |

## Mensagens Acionáveis (`mensagens.rs`)

- **Saída de áudio indisponível**:
  `"Saída de áudio do headset indisponível — verifique se o HyperX Cloud Flight está habilitado nas configurações de som do sistema."`
- **Falha ao ler volume**:
  `"Não foi possível ler o volume do headset — verifique o serviço de áudio do sistema."`
- **Falha ao alterar volume/mudo**:
  `"Não foi possível alterar o volume — verifique se o dispositivo de áudio está ativo nas configurações do sistema."`

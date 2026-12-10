# DESIGN.md — Design system do HXCF

Estilo: **Glassmorphism**. Cor principal: **vermelho do Material Design** (`Red 500`,
`#F44336`).

Este documento é obrigatório para toda interface do HXCF (princípio VII da
[constituição](.specify/memory/constitution.md)). Use sempre os tokens abaixo e nunca valores
soltos no código. Os nomes dos tokens seguem o princípio VI: em português, sem acentos, e no
código em `SCREAMING_SNAKE_CASE` (ex.: `COR_PRIMARIA`, `RAIO_CARTAO`).

## 1. Princípios visuais

1. **Vidro sobre luz vermelha.** Os cartões são painéis translúcidos com desfoque, sobre um
   fundo escuro com manchas de luz vermelha. O vermelho aparece no fundo e nos destaques, não
   em grandes áreas sólidas.
2. **Informação primeiro.** O nível de bateria e o estado de conexão são o que o usuário lê
   primeiro. Decoração nunca compete com eles.
3. **Legível sempre.** Todo texto atinge contraste WCAG AA (4,5:1) no pior caso de fundo. Se
   o vidro atrapalhar a leitura, aumenta-se a opacidade, não se diminui o texto.
4. **Igual em Windows e Linux.** O mesmo layout e os mesmos tokens nas duas plataformas; só o
   desfoque pode cair para o fallback (seção 7).

## 2. Cores

### 2.1 Paleta Material Red (referência)

| Token | Hex | Uso |
|---|---|---|
| `VERMELHO_50` | `#FFEBEE` | Texto sobre vermelho escuro, fundos claros sutis |
| `VERMELHO_100` | `#FFCDD2` | Realce suave |
| `VERMELHO_200` | `#EF9A9A` | Texto de destaque no tema escuro |
| `VERMELHO_300` | `#E57373` | Hover no tema escuro |
| `VERMELHO_400` | `#EF5350` | Primária no tema escuro (texto e ícones) |
| `VERMELHO_500` | `#F44336` | **Cor principal** (marca, brilhos, trilhas preenchidas) |
| `VERMELHO_600` | `#E53935` | Hover de botões |
| `VERMELHO_700` | `#D32F2F` | Botão primário com texto branco; primária no tema claro |
| `VERMELHO_800` | `#C62828` | Botão pressionado |
| `VERMELHO_900` | `#B71C1C` | Mancha de luz do fundo |
| `VERMELHO_A200` | `#FF5252` | Brilho/realce de foco |
| `VERMELHO_A400` | `#FF1744` | Alerta crítico (bateria ≤ 5%) |

> Texto branco sobre `#F44336` tem contraste de ~3,7:1, que **não** passa AA para texto
> normal. Para botão com texto, use `VERMELHO_700` (`#D32F2F`, ~5:1). `#F44336` fica para
> ícones grandes, trilhas, brilhos e elementos não textuais.

### 2.2 Tokens semânticos

| Token | Tema escuro (padrão) | Tema claro |
|---|---|---|
| `COR_PRIMARIA` | `#EF5350` | `#D32F2F` |
| `COR_PRIMARIA_FORTE` | `#F44336` | `#F44336` |
| `COR_SOBRE_PRIMARIA` | `#FFFFFF` | `#FFFFFF` |
| `COR_FUNDO_BASE` | `#120809` | `#FFF5F5` |
| `COR_MANCHA_1` | `#B71C1C` @ 55% | `#FF8A80` @ 45% |
| `COR_MANCHA_2` | `#F44336` @ 35% | `#FFCDD2` @ 60% |
| `COR_VIDRO` | `rgba(255,255,255,0.08)` | `rgba(255,255,255,0.55)` |
| `COR_VIDRO_ELEVADO` | `rgba(255,255,255,0.14)` | `rgba(255,255,255,0.72)` |
| `COR_BORDA_VIDRO` | `rgba(255,255,255,0.18)` | `rgba(255,255,255,0.65)` |
| `COR_BRILHO_BORDA` | `rgba(255,255,255,0.35)` (topo) | `rgba(255,255,255,0.9)` (topo) |
| `COR_TEXTO` | `#FFFFFF` | `#1A0E0F` |
| `COR_TEXTO_SECUNDARIO` | `rgba(255,255,255,0.72)` | `rgba(26,14,15,0.70)` |
| `COR_TEXTO_DESABILITADO` | `rgba(255,255,255,0.40)` | `rgba(26,14,15,0.38)` |
| `COR_SUCESSO` | `#66BB6A` | `#2E7D32` |
| `COR_AVISO` | `#FFB74D` | `#E65100` |
| `COR_ERRO` | `#FF5252` | `#C62828` |

O tema segue o tema do sistema operacional. O escuro é o padrão quando o tema do sistema não
puder ser lido.

### 2.3 Fundo

- Base `COR_FUNDO_BASE`.
- Duas manchas radiais desfocadas: `COR_MANCHA_1` no canto superior esquerdo (~60% da
  largura) e `COR_MANCHA_2` no canto inferior direito (~45% da largura).
- O fundo é estático. Não anime as manchas (consome bateria e distrai).

## 3. Vidro (superfícies)

| Token | Valor | Uso |
|---|---|---|
| `DESFOQUE_VIDRO` | `24px` | Cartões |
| `DESFOQUE_VIDRO_ELEVADO` | `32px` | Diálogos, menus, toasts |
| `SATURACAO_VIDRO` | `160%` | Realce das cores atrás do vidro |
| `ESPESSURA_BORDA` | `1px` | Borda `COR_BORDA_VIDRO` |
| `SOMBRA_VIDRO` | `0 8px 32px rgba(0,0,0,0.35)` (escuro) / `rgba(183,28,28,0.12)` (claro) | Cartões |
| `SOMBRA_ELEVADA` | `0 16px 48px rgba(0,0,0,0.45)` | Diálogos |

Receita de um cartão de vidro:

1. Preenchimento `COR_VIDRO`.
2. Desfoque de fundo `DESFOQUE_VIDRO` com saturação `SATURACAO_VIDRO`.
3. Borda de 1px `COR_BORDA_VIDRO`, com 1px de `COR_BRILHO_BORDA` só na aresta superior
   (simula reflexo).
4. Sombra `SOMBRA_VIDRO`.
5. Raio `RAIO_CARTAO`.

Não empilhe mais de dois níveis de vidro. Vidro sobre vidro fica turvo e ilegível.

## 4. Tipografia

Fonte: **Inter** (embutida no aplicativo, para ficar igual nas duas plataformas). Números de
bateria e volume usam algarismos tabulares, para não "pular" quando o valor muda.

| Token | Tamanho / altura | Peso | Uso |
|---|---|---|---|
| `TEXTO_DESTAQUE` | 48 / 56 | 700 | Porcentagem de bateria |
| `TEXTO_TITULO` | 20 / 28 | 600 | Título da janela |
| `TEXTO_SUBTITULO` | 15 / 22 | 600 | Título de cartão |
| `TEXTO_CORPO` | 14 / 20 | 400 | Texto geral |
| `TEXTO_ROTULO` | 13 / 18 | 500 | Botões, rótulos, chips |
| `TEXTO_LEGENDA` | 12 / 16 | 400 | Ajuda, notas, "experimental" |

Nenhum texto abaixo de 12px.

## 5. Forma, espaço e movimento

| Token | Valor |
|---|---|
| `RAIO_CARTAO` | `20px` |
| `RAIO_CONTROLE` | `12px` |
| `RAIO_CHIP` | `999px` (pílula) |
| `ESPACO_1` … `ESPACO_6` | `4, 8, 12, 16, 24, 32px` |
| `MARGEM_JANELA` | `ESPACO_5` (24px) |
| `INTERVALO_CARTOES` | `ESPACO_4` (16px) |
| `DURACAO_RAPIDA` | `120ms` (hover, pressão) |
| `DURACAO_PADRAO` | `200ms` (troca de estado) |
| `CURVA_PADRAO` | `cubic-bezier(0.2, 0, 0, 1)` (Material standard) |

Se o sistema pedir menos movimento, as transições passam a ser instantâneas.

## 6. Layout e componentes

### 6.1 Janela

- Janela compacta: largura **380px**, altura mínima **560px**, redimensionável só na vertical.
- Uma coluna de cartões, nesta ordem: **Conexão → Bateria → Volume → LED → Scroll**.
- Cabeçalho com o nome do aplicativo e o chip de conexão.

### 6.2 Chip de conexão (`specs/001`)

Pílula de vidro com ponto colorido e rótulo:

| Estado | Ponto | Rótulo |
|---|---|---|
| Conectado | `COR_SUCESSO` | "Conectado" |
| Headset desligado / fora de alcance | `COR_AVISO` | "Headset desligado" |
| Não encontrado | `COR_TEXTO_DESABILITADO` | "Headset não encontrado" |
| Sem permissão | `COR_ERRO` | "Sem permissão" + link "Como resolver" |
| Ocupado | `COR_AVISO` | "Em uso por outro programa" |

Sem conexão, os cartões de Volume, LED e Scroll ficam com opacidade de 40% e não respondem.

### 6.3 Cartão de bateria (`specs/002`)

- Anel de progresso circular (traço de 8px): trilha `COR_BORDA_VIDRO`, preenchimento
  `COR_PRIMARIA_FORTE` com brilho `VERMELHO_A200` a 30%.
- Porcentagem no centro com `TEXTO_DESTAQUE`.
- Abaixo: "Carregando" (ícone de raio animado de forma sutil) ou "Carga completa".
- ≤ 15%: anel e número em `COR_AVISO`. ≤ 5%: anel e número em `VERMELHO_A400`.
- Sem leitura: "—" no centro, nunca um valor antigo.

### 6.4 Cartão de volume (`specs/003`)

- Slider horizontal: trilha de 6px `COR_BORDA_VIDRO`, parte preenchida em
  `COR_PRIMARIA_FORTE`, alça circular de 20px em vidro elevado com borda `COR_PRIMARIA`.
- Valor em % à direita, com algarismos tabulares.
- Botão de silenciar à esquerda (ícone). Silenciado: ícone e trilha em
  `COR_TEXTO_DESABILITADO`.
- Passo de 1% pelas setas do teclado e 10% com Page Up/Page Down.

### 6.5 Cartão de LED (`specs/004`)

- Controle segmentado de vidro com três opções: **Fixo · Pulsando · Desligado**.
- Opção ativa: fundo `VERMELHO_700` com texto `COR_SOBRE_PRIMARIA`.
- Modo desconhecido: nenhuma opção ativa, legenda "Modo atual desconhecido".
- Enquanto aguarda confirmação: indicador de progresso fino sob o controle. Em falha: legenda
  em `COR_ERRO`, sem nova tentativa automática.

### 6.6 Cartão de scroll (`specs/005`)

- Só aparece depois que o usuário liga a funcionalidade experimental nas configurações.
- Chip "Experimental" (contorno `COR_AVISO`, texto `TEXTO_LEGENDA`) ao lado do título.
- Interruptor (switch): ligado = trilha `VERMELHO_700` e polegar branco; desligado = trilha
  `COR_VIDRO_ELEVADO`.
- Legenda com o modo em uso: "Pelo headset" ou "Pelo aplicativo — a roda volta a funcionar
  quando o app é fechado".

### 6.7 Botões

| Tipo | Fundo | Texto | Hover | Pressionado |
|---|---|---|---|---|
| Primário | `VERMELHO_700` | `COR_SOBRE_PRIMARIA` | `VERMELHO_600` | `VERMELHO_800` |
| Secundário (vidro) | `COR_VIDRO_ELEVADO` | `COR_TEXTO` | +6% de opacidade | −4% de opacidade |
| Texto | transparente | `COR_PRIMARIA` | fundo `COR_VIDRO` | fundo `COR_VIDRO_ELEVADO` |

Altura mínima de 36px e área de toque/clique mínima de 40×40px.

### 6.8 Notificações

- O aviso de bateria baixa usa a notificação nativa do sistema operacional, não um toast
  interno.
- Toasts internos (confirmação/erro de LED, por exemplo) usam vidro elevado e somem após 4s.

## 7. Fallback sem desfoque

Alguns ambientes não oferecem desfoque real de fundo (Linux sem compositor, Windows com
transparência desativada, modo de alto contraste). Nesses casos:

- `COR_VIDRO` vira opaco: `#2A1416` (escuro) / `#FFFFFF` (claro).
- `COR_VIDRO_ELEVADO` vira `#3A1C1F` (escuro) / `#FFF5F5` (claro).
- Bordas, raios, espaçamentos e tipografia continuam iguais.
- **Alto contraste do sistema:** remova manchas, sombras e transparências e use as cores do
  sistema.

O aplicativo nunca depende do desfoque para ser legível.

## 8. Acessibilidade

- Contraste AA (4,5:1 para texto, 3:1 para componentes) medido contra o pior caso do fundo
  atrás do vidro.
- Foco visível: anel de 2px `VERMELHO_A200` com 2px de afastamento, em todos os controles.
- Tudo operável por teclado, na ordem visual dos cartões.
- Estados nunca são indicados só por cor: sempre há rótulo ou ícone junto.
- Todos os controles têm nome acessível em português.

## 9. Ícones

Material Symbols Rounded, peso 400, 20px (24px no cabeçalho), cor `COR_TEXTO` ou
`COR_PRIMARIA` quando ativos. Ícones de referência: `battery_*`, `bolt`, `volume_up`,
`volume_off`, `lightbulb`, `mouse` (scroll), `link` / `link_off` (conexão).

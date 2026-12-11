<img src="assets/hxcf-logo.svg" alt="HXCF" width="240">

HyperX Cloud Flight App: um aplicativo de bandeja para Windows e Linux que mostra o estado do
headset **HyperX Cloud Flight**: conexão, bateria e volume (e, nas próximas versões, scroll).

Nesta versão ele detecta o receptor USB e mostra um de cinco estados: **Conectado**, **Headset
desligado ou fora de alcance**, **Headset não encontrado**, **Sem permissão** e **Em uso por
outro programa**. Conectado, mostra também o nível de bateria (veja [Bateria](#bateria)) e
permite ajustar o volume e silenciar o áudio do headset (veja [Volume](#volume)).
Nenhuma configuração de firmware do headset é alterada.

![Tela principal do HXCF](assets/captura-tela.jpg)

## Modelos suportados

| Modelo | VID | PID |
|---|---|---|
| HyperX Cloud Flight | `0951` | `16C4` |
| HyperX Cloud Flight | `0951` | `1723` |

Outros modelos HyperX são ignorados.

## Compilar e rodar

Pré-requisitos:

- Rust `stable` (via [rustup](https://rustup.rs)).
- **Windows:** Visual Studio Build Tools com a carga de trabalho C++. Não precisa de
  administrador nem de drivers extras para usar o aplicativo.
- **Linux:** `libudev-dev`, `libgtk-3-dev`, `libxdo-dev`, `libayatana-appindicator3-dev` e
  `libpulse-dev` (nomes do Debian/Ubuntu).

```sh
cargo run -p hxcf-aplicativo --release
```

Testes (não precisam do headset):

```sh
cargo test --workspace
```

Testes com o headset real:
`cargo test -p hxcf-nucleo --test hardware -- --ignored --nocapture --test-threads=1`.

## Linux: permissão de acesso

Sem esta regra, o aplicativo mostra **Sem permissão** em vez de encontrar o headset. Não execute
o aplicativo como administrador; instale a regra udev do projeto:

```sh
sudo cp empacotamento/linux/70-hxcf.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Depois, desconecte e reconecte o receptor USB. A regra dá acesso só ao usuário da sessão ativa.

No GNOME, o ícone da bandeja precisa da extensão **AppIndicator**. Sem ela, a janela continua
funcionando normalmente e fechá-la encerra o aplicativo.

## Bandeja e início automático

- Fechar a janela a esconde na bandeja; o menu da bandeja tem **Abrir HXCF** e **Sair**.
- A opção **Iniciar com o sistema** (desligada por padrão) abre o HXCF no login, só na bandeja.
  Ela é guardada no próprio sistema, sem precisar de administrador:
  - Windows: valor `HXCF` em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
  - Linux: `~/.config/autostart/hxcf.desktop`.

## Bateria

- Com o headset conectado, a janela mostra a porcentagem de bateria, atualizada a cada 5 s
  (uma consulta de status; nenhuma configuração do headset é alterada).
- Com o cabo ligado aparece **Carregando** (o headset não informa a porcentagem enquanto
  carrega). Quando a carga termina, aparece 100%.
- Para evitar que o número pisque, sem carregar ele só desce, e só depois de duas leituras
  seguidas mais baixas.
- **Aviso de bateria baixa:** uma notificação do sistema ao chegar a 15%, uma vez por descarga
  (volta a valer ao carregar ou quando a bateria chega a 20% ou mais). Funciona com a janela
  escondida.
  Pode ser desligado na janela, em **Avisar quando a bateria estiver baixa**.
  - Linux: precisa de um serviço de notificações (GNOME e KDE já têm).
  - Windows: as notificações precisam estar ativadas em Configurações → Sistema →
    Notificações. A notificação aparece atribuída ao **Windows PowerShell**.

### Preferências

Ficam em `preferencias.conf` (uma `chave=valor` por linha, valores `sim`/`nao`):

- Windows: `%APPDATA%\HXCF\preferencias.conf`
- Linux: `~/.config/hxcf/preferencias.conf` (ou `$XDG_CONFIG_HOME/hxcf/`)

| Chave | Padrão | O que faz |
|---|---|---|
| `aviso_bateria_baixa` | `sim` | Notificação de bateria baixa (também pela janela) |
| `carga_completa_experimental` | `nao` | **Experimental:** mostra "Carga completa" no fim da carga. Ainda não verificado em hardware; vale a partir do próximo início do app |
| `scroll_experimental` | `nao` | **Experimental:** exibe o cartão **Scroll** para habilitar/desabilitar a roda de volume |
| `scroll_desabilitado` | `nao` | Mantém a escolha de bloqueio da roda entre sessões (preservada ao desativar `scroll_experimental`) |

## Volume

- Quando o headset está **Conectado** e a saída de áudio está disponível no sistema, a janela
  permite ajustar o volume do HyperX Cloud Flight (0–100%, em passos de 1%) e silenciar/reativar
  o áudio.
- O controle atua diretamente sobre o mixer de áudio nativo do sistema (Core Audio no Windows;
  PipeWire ou PulseAudio no Linux), identificado exclusivamente pelo VID/PID do Cloud Flight, sem
  alterar outros dispositivos de áudio nem o dispositivo padrão.
- Mudanças feitas pela roda física do headset ou pelo mixer do sistema são refletidas
  automaticamente na janela.
- O aplicativo nunca altera o volume sozinho ao abrir.

## Scroll (experimental)

- Recurso experimental desligado por padrão; ative **Desabilitar roda de volume (experimental)**
  nas configurações da janela para exibir o cartão **Scroll**.
- **Linux (X11 e Wayland):** usa o modo alternativo (`Pelo aplicativo`), bloqueando
  exclusivamente o dispositivo de entrada do Cloud Flight via `evdev` (`EVIOCGRAB`) sem afetar
  teclado ou outros periféricos. Exige a regra `empacotamento/linux/70-hxcf.rules` instalada e
  recarregada. O bloqueio continua ativo com a janela minimizada na bandeja e é liberado ao clicar
  em **Sair** ou desativar a opção experimental.
- **Windows:** usa o modo alternativo (`Pelo aplicativo`) via Raw Input (`WM_INPUT`) filtrado
  exclusivamente para o Cloud Flight e reversão imediata pelo Core Audio, sem precisar de
  administrador nem afetar teclas de volume do teclado (pode haver um breve salto audível de fração
  de segundo antes da reversão).

## Privacidade

O HXCF não acessa a rede e não envia nenhum dado (sem telemetria).

## Desenvolvimento

O projeto segue o fluxo Spec Kit e a [constituição](.specify/memory/constitution.md); veja
[AGENTS.md](AGENTS.md) e as specs em [specs/](specs/).

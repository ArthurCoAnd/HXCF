# Contrato: Estados e mensagens da interface (bandeja + janela)

**Feature**: `001-device-connection`. Todas as mensagens são em pt-BR e acionáveis (FR-007).
As strings ficam em um único módulo de `hxcf-aplicativo` (`mensagens.rs`); testes verificam que cada
estado tem título e ação não vazios.

## Estado → apresentação

| `EstadoConexao` | Ícone da bandeja | Título (janela e tooltip) | Ação exibida |
|---|---|---|---|
| `Conectado` | colorido | "Conectado — HyperX Cloud Flight" | — |
| `HeadsetDesligado` | cinza | "Headset desligado ou fora de alcance" | "Ligue o headset e aproxime-o do receptor USB." |
| `NaoEncontrado` | cinza com X | "Headset não encontrado" | "Conecte o receptor USB do HyperX Cloud Flight." |
| `SemPermissao` (Linux) | alerta | "Sem permissão para acessar o headset" | "Instale a regra udev do HXCF (veja o README, seção Linux) e reconecte o receptor. Não execute o aplicativo como administrador." |
| `Ocupado` | alerta | "Headset em uso por outro programa" | "Feche o software oficial da HyperX (NGENUITY) ou outro programa que esteja usando o headset." |

## Avisos (`EventoConexao::Aviso`)

| Erro | Texto |
|---|---|
| `Desconectado` | "O receptor USB foi removido. A operação foi cancelada; conecte-o novamente." |
| `Hid(_)` | "Falha ao se comunicar com o headset. Feche outros programas que usem o headset, reconecte o receptor USB e, se persistir, reinicie o aplicativo." |

Falha ao iniciar o acesso HID (`TransporteHidapi::novo`): "Não foi possível acessar os
dispositivos USB. Reinicie o aplicativo; se persistir, reinicie o computador."

## Informações adicionais

- `receptores_extras > 0`: linha "Mais de um receptor encontrado; o HXCF continua usando
  o atual. Remova os outros para usar outro."
- A janela abre ao iniciar o app; fechá-la a esconde na bandeja (ou encerra o app, se não
  houver bandeja disponível). Iniciado com `--bandeja` (início automático) e com bandeja
  disponível, o app abre só na bandeja. O tooltip da bandeja sempre mostra o título do estado
  atual.

## Opção "Iniciar com o sistema" (FR-009)

- Caixa de seleção na janela: "Iniciar com o sistema", desmarcada por padrão; reflete o estado
  lido do SO ao abrir a janela.
- Falha ao ativar: "Não foi possível ativar o início automático. Verifique se a pasta
  ~/.config/autostart pode ser gravada (Linux) ou tente novamente (Windows)." — a caixa volta
  ao estado real.
- Falha ao desativar: "Não foi possível desativar o início automático. Remova a entrada HXCF
  dos aplicativos de inicialização do sistema." — a caixa volta ao estado real.
- A janela atualiza sem ação do usuário ao receber `EventoConexao` (US2).

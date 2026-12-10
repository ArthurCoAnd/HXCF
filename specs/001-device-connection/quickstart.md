# Quickstart / Validação: Detecção e Conexão do Headset

**Feature**: `001-device-connection`. Contratos: [core-api](./contracts/core-api.md),
[mensagens](./contracts/ui-mensagens.md). Estados: [data-model](./data-model.md).

## Pré-requisitos

- Rust `stable` com `rustfmt` e `clippy`.
- **Linux**: `libudev-dev` (hidapi hidraw), `libgtk-3-dev`, `libxdo-dev` e
  `libayatana-appindicator3-dev` (tray-icon). O `ci.yml` instala os mesmos pacotes apt no
  `ubuntu-latest`. Bandeja: KDE, ou GNOME com extensão AppIndicator (sem ela, só a janela).
- **Windows**: nenhum driver extra; usuário sem privilégios de administrador.
- Para os testes manuais: receptor USB e headset HyperX Cloud Flight (PID `16C4` ou `1723`).

## 1. Validação sem hardware (CI, ambos os SOs)

```powershell
cargo fmt --all --check
```

```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

```powershell
cargo test --workspace
```

Esperado: tudo passa sem headset. Os testes cobrem, com `TransporteSimulado`:

- `Modelo::de_ids` aceita só os dois PIDs; outro HyperX é ignorado.
- Parsing de `64 01`/`64 03`, resposta de status de 15/20 bytes, e bytes inválidos/curtos.
- Cada transição de [data-model](./data-model.md#transições), inclusive: sem resposta →
  `HeadsetDesligado`; `PermissionDenied` → `SemPermissao`; dois receptores →
  `receptores_extras = 1`; remoção no meio da leitura → `NaoEncontrado` + `Aviso`.
- No máximo uma `CONSULTA_STATUS` por abertura/evento e nenhuma após falha de escrita; com
  `intervalo_consulta_periodica = Some(4 s)`, uma por ciclo só em `Conectado`, e sem resposta →
  `HeadsetDesligado`.
- Escolha do receptor ativo (R14): mantém o atual quando outro aparece; ao iniciar, prefere o
  que responde; sem resposta, o primeiro em ordem de enumeração.
- Início automático (R15): ativar/desativar num diretório temporário (Linux) ou com um nome de
  valor exclusivo de teste no `HKCU\...\Run` (Windows), removido ao final; desativar sem
  entrada não é erro.
- Toda variante de estado/erro tem mensagem com ação (FR-007).

## 2. Testes com hardware (`#[ignore]`)

```powershell
cargo test --workspace -- --ignored
```

Esperado com receptor + headset ligado: dispositivo enumerado, consulta respondida em < 1 s.
Registrar o resultado (SO, PID) na descrição do PR.

## 3. Linux: regra udev

```bash
sudo cp empacotamento/linux/70-hxcf.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger
```

Reconectar o receptor. Para testar US3, remover a regra, recarregar e reconectar.

## 4. Roteiro manual (rodar igual em Windows e Linux — SC-004)

Executar com `cargo run -p hxcf-aplicativo --release`.

| # | Passo | Resultado esperado |
|---|---|---|
| M1 | Receptor conectado, headset ligado; abrir o app | "Conectado — HyperX Cloud Flight" em ≤ 2 s (SC-001) |
| M2 | Receptor conectado, headset desligado; abrir o app | "Headset desligado ou fora de alcance" |
| M3 | Sem receptor; abrir o app | "Headset não encontrado" + ação de conectar o receptor |
| M4 | App aberto em "Conectado"; desligar headset | "Headset desligado…" em ≤ 5 s (SC-002) |
| M5 | App em "não encontrado"; conectar receptor e ligar headset | "Conectado" em ≤ 5 s |
| M6 | Remover o receptor com o app aberto | "Headset não encontrado" em ≤ 5 s |
| M7 | (Linux) sem regra udev; abrir o app | "Sem permissão…" com passo udev, nunca "não encontrado" (SC-003) |
| M8a | Dois receptores, só um com headset ligado; abrir o app | Usa o receptor com headset ligado ("Conectado") e mostra o aviso de mais de um receptor |
| M8b | App em "Conectado" com o receptor A; conectar o receptor B com headset ligado | Continua no receptor A; aparece o aviso de mais de um receptor |
| M8c | Remover o receptor A da situação M8b | Passa ao receptor B em ≤ 5 s |
| M12 | Abrir o app pela primeira vez | "Iniciar com o sistema" desmarcada; nenhuma entrada de início automático no SO |
| M13 | Marcar a opção, sair da sessão e entrar de novo (sem admin) | App inicia só na bandeja (janela fechada) e mostra o estado correto; a opção aparece marcada |
| M14 | Desmarcar a opção e reiniciar a sessão | App não inicia; entrada removida (Windows: `HKCU\...\Run` sem `HXCF`; Linux: sem `~/.config/autostart/hxcf.desktop`) |
| M9 | (Windows) software oficial aberto | "Conectado" ou "Headset em uso por outro programa", nunca travar |
| M10b | App em "Conectado"; afastar o headset até perder o sinal | "Headset desligado…" em ≤ 5 s (valida a inferência de research R5; se falhar, ativar o fallback periódico) |
| M11 | (Linux) GNOME sem extensão AppIndicator; abrir o app | A janela abre e mostra o estado normalmente |
| M10 | Durante M1–M14 | Nenhuma alteração de configuração no headset (volume/LED inalterados) |

Repetir M4–M6 cinco vezes cada; 100% devem passar (SC-002).

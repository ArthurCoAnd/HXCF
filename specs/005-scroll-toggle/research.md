# Pesquisa (Fase 0): Habilitar/Desabilitar Scroll (Roda de Volume)

**Feature**: `005-scroll-toggle` | **Data**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

Fontes públicas consultadas: `S1`–`S3` descritas em
[specs/001-device-connection/research.md](../001-device-connection/research.md) (R13) e busca web
sobre protocolo HID do HyperX Cloud Flight (`0x0951:0x16C4` e `0x0951:0x1723`), APIs de
interceptação de entrada no Linux (`evdev` / `EVIOCGRAB` / `uaccess`) e no Windows (`WH_KEYBOARD_LL`,
Raw Input `WM_INPUT`, `CreateFileW` HID Consumer Control).

---

## R1. Comando HID do headset para desabilitar a roda (Princípio III)

- **Achado**: nenhuma fonte (`S1`–`S3`) documenta comando HID de escrita para habilitar ou
  desabilitar a roda física de volume no HyperX Cloud Flight (`0x0951:0x16C4` e `0x0951:0x1723`),
  e o próprio software oficial (HyperX NGENUITY) não oferece essa função. A roda física opera como
  um controle padrão HID Consumer Control (`Usage Page 0x0C`, `Usage 0x01`), emitindo eventos de
  *Volume Increment* e *Volume Decrement* para o sistema operacional.
- **Decision**: **nenhuma escrita HID** será enviada ao headset. O sistema opera no **modo
  alternativo** (`ModoScroll::PeloAplicativo`), mantendo a variante `ModoScroll::PeloHeadset` no
  modelo de domínio apenas para extensão futura caso um comando documentado e verificado em
  hardware real venha a ser descoberto.
- **Alternatives considered**:
  - *Enviar pacotes HID exploratórios para tentar desligar a roda*: rejeitado por violar o
    Princípio III da constituição (proibido enviar comandos de escrita cujo formato não esteja
    documentado e verificado no repositório).

---

## R2. Modo alternativo no Linux (X11 e Wayland, sem root)

- **Achado**: no Linux, o kernel expõe a interface Consumer Control (`0x000C/0x0001`) do receptor
  USB como um dispositivo de entrada `evdev` (`/dev/input/event*`) com `id/vendor = 0951`,
  `id/product = 16c4` ou `1723` e suporte às teclas `KEY_VOLUMEUP` (115) e `KEY_VOLUMEDOWN` (114).
  A chamada `ioctl(fd, EVIOCGRAB, 1)` concede acesso exclusivo a esse nó `evdev` para o processo
  que o abriu, impedindo que o `libinput`, o servidor X11 ou o compositor Wayland recebam os
  eventos da roda — sem afetar nenhum outro dispositivo (como teclado ou mouse) e sem gerar salto
  audível de volume. Quando o descritor de arquivo é fechado (inclusive em caso de crash ou
  encerramento forçado do processo), o kernel libera o `EVIOCGRAB` automaticamente.
  Para acesso sem `root`, basta ampliar `empacotamento/linux/70-hxcf.rules` com `TAG+="uaccess"`
  para `SUBSYSTEM=="input", KERNEL=="event*"` nos mesmos VID/PID já documentados.
- **Decision**: implementar o bloqueador no Linux via `evdev` (`open` + verificação de
  `EVIOCGBIT(EV_KEY)` para `KEY_VOLUMEUP`/`KEY_VOLUMEDOWN` + `ioctl(..., EVIOCGRAB, 1)`), usando a
  crate `libc` (já presente no grafo de dependências do projeto via `hidapi`/`eframe`, sem exigir
  pacotes `apt` extras no CI), identificando o nó em `/sys/class/input/event*/device/id/{vendor,product}`
  e ampliando `empacotamento/linux/70-hxcf.rules`.
- **Rationale**: funciona igualmente em X11 e Wayland sem `root`, isola 100% apenas o HyperX Cloud
  Flight (FR-002), impede qualquer salto audível antes do sistema operacional (SC-001) e restaura
  a roda automaticamente ao fechar ou encerrar o processo (FR-005, FR-008).
- **Alternatives considered**:
  - *Hook X11 (`XGrabKey`)*: rejeitado — não funciona em sessões Wayland e não isola eventos por
    dispositivo físico.
  - *Reverter o volume via PulseAudio/PipeWire após a mudança*: rejeitado na clarificação Q1 por
    causar salto audível momentâneo (viola FR-002 e SC-001).
  - *Crate `evdev` completa*: desnecessária para abrir um único nó e emitir `EVIOCGBIT`/`EVIOCGRAB`;
    `libc` mantém o escopo mínimo e zero dependências transitivas novas.

---

## R3. Modo alternativo no Windows (Raw Input + reversão via Core Audio, sem administrador)

- **Achado**: no Windows em espaço de usuário (sem privilégios de administrador e sem driver de
  filtro em modo kernel), `WH_KEYBOARD_LL` não identifica o dispositivo HID de origem (`hDevice`),
  enquanto `CreateFileW` exclusivo em `0x000C/0x0001` falha com `ERROR_SHARING_VIOLATION`. Porém,
  Raw Input (`WM_INPUT`) identifica exatamente `RAWINPUTHEADER.hDevice` e permite filtrar pelo
  `RIDI_DEVICENAME` (`VID_0951` + `PID_16C4`/`PID_1723`), e `ControleAudioSistema` (Core Audio)
  permite reverter imediatamente o volume apenas do Cloud Flight.
- **Decision**: implementar o modo alternativo no Windows usando Raw Input (`WM_INPUT`,
  `Usage Page 0x0C / Usage 0x01`, `RIDEV_INPUTSINK`) em janela oculta (`HWND_MESSAGE`) para
  detectar giros exclusivamente do Cloud Flight e reverter imediatamente o volume via
  `ControleAudioSistema`, preservando teclas de volume de outros periféricos e ajustes feitos pelo
  slider do próprio aplicativo.
- **Rationale**: entrega a funcionalidade no Windows sem privilégios de administrador nem drivers
  extras (atendendo às Restrições Técnicas da Constituição) e sem afetar outros periféricos
  (FR-002), aceitando um breve salto audível de fração de segundo (revisão solicitada pelo usuário
  em 2026-12-10).
- **Alternatives considered**:
  - *Bloqueio global via `WH_KEYBOARD_LL`*: rejeitado — quebraria teclas de volume de outros
    periféricos (viola FR-002).
  - *Declarar Windows indisponível*: substituído pela decisão do usuário de aceitar o breve salto
    audível para ter suporte no Windows sem administrador.

---

## R4. Bandeja do sistema e ciclo de vida (FR-008, FR-010)

- **Achado**: `crates/hxcf-aplicativo/src/bandeja.rs` e `janela.rs` já mantêm o aplicativo em
  execução minimizado na bandeja do sistema ao fechar a janela principal (escondendo o viewport no
  Windows/Linux quando a bandeja está ativa) e oferecem as ações explícitas `"Abrir HXCF"` e
  `"Sair"` no menu da bandeja.
- **Decision**: reutilizar a bandeja existente sem adicionar novas dependências, garantindo que o
  encerramento pelo menu `"Sair"` execute a liberação explícita do bloqueio de scroll (ou o fechamento
  limpo do descritor antes de encerrar o processo).
- **Alternatives considered**:
  - *Substituir ou reescrever o sistema de bandeja*: desnecessário; a infraestrutura atual já atende
    FR-010.

---

## R5. Persistência local e flag experimental (FR-003, FR-004, FR-005)

- **Achado**: `crates/hxcf-aplicativo/src/preferencias.rs` persiste configurações locais simples
  em `preferencias.conf` (`chave=valor`, formato `sim`/`nao`, tolerante a arquivo ausente ou linhas
  inválidas).
- **Decision**: adicionar duas chaves booleanas a `Preferencias`:
  - `scroll_experimental` (padrão `nao` — FR-004);
  - `scroll_desabilitado` (padrão `nao` — FR-003, preservada mesmo quando `scroll_experimental` é
    desativado, conforme clarificação Q5 e FR-005).
  Ao desativar `scroll_experimental`, o aplicativo libera imediatamente o bloqueio (restaurando a
  roda sem reiniciar o headset, SC-003) sem sobrescrever `scroll_desabilitado`. Ao reativar
  `scroll_experimental`, `scroll_desabilitado` é lido e reaplicado automaticamente (se o headset
  estiver conectado e a plataforma suportar).
- **Alternatives considered**:
  - *Zerar `scroll_desabilitado` ao desativar a opção experimental*: rejeitado pela clarificação Q5.

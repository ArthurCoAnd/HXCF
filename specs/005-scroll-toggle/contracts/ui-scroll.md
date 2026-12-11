# Contrato de Interface: Scroll Experimental (`hxcf-aplicativo`)

**Feature**: `005-scroll-toggle` | **Data**: 2026-12-10 | **Spec**: [spec.md](./spec.md) | **Design**: [DESIGN.md](../../../DESIGN.md)

---

## 1. Opção Experimental nas Configurações

Localizada no cartão de preferências/configurações da janela principal:

- **Rótulo**: `"Desabilitar roda de volume (experimental)"` (ou equivalente claro em português).
- **Estado padrão**: desmarcada (`scroll_experimental = false`, FR-004).
- **Efeito ao marcar**: exibe imediatamente o cartão **Scroll** na janela (na ordem `Conexão → Bateria → Volume → Scroll`, conforme `DESIGN.md §6.1`) e grava `scroll_experimental=sim` em `preferencias.conf`. Se houver uma escolha salva anterior (`scroll_desabilitado=sim`) e o headset estiver conectado e suportado, reaplica automaticamente (FR-005, Clarificação Q5).
- **Efeito ao desmarcar**: oculta o cartão **Scroll**, libera imediatamente qualquer bloqueio ativo (sem reiniciar o headset, SC-003) e grava `scroll_experimental=nao`, **preservando** o valor de `scroll_desabilitado`.
- **Erro ao gravar**: reverte a caixa para o valor anterior e exibe toast/aviso acionável (`FALHA_SALVAR_PREFERENCIA`).

---

## 2. Cartão de Scroll (`DESIGN.md §6.6`)

Exibido apenas quando `scroll_experimental == true`.

### Estrutura Visual

1. **Cabeçalho do cartão**:
   - Título `"Scroll"` (`TEXTO_SUBTITULO`, `COR_TEXTO`).
   - Chip `"Experimental"` ao lado do título: contorno `COR_AVISO`, texto `TEXTO_LEGENDA`.
2. **Controle principal**:
   - Rótulo do controle: `"Desabilitar roda de volume"`.
   - Rótulo de estado: `"Roda de volume desabilitada"` (interruptor ligado = bloqueio ativo) / `"Roda de volume habilitada"` (interruptor desligado = bloqueio inativo) — FR-006, estado nunca indicado só por cor.
   - Interruptor (switch):
     - Ligado (scroll desabilitado): trilha `VERMELHO_700`, polegar branco (`#FFFFFF`).
     - Desligado (scroll habilitado): trilha `COR_VIDRO_ELEVADO`.
     - Foco visível: anel `2px` `VERMELHO_A200` com `2px` de afastamento (`DESIGN.md §8`).
     - Operável por teclado (`Espaço` / `Enter`) e com nome acessível em português (`"Desabilitar roda de volume"`).
   - Comportamento ao alternar: envia `controle_scroll.definir_desabilitado(novo)` e grava `scroll_desabilitado` em `preferencias.conf` (exibindo `FALHA_SALVAR_PREFERENCIA` se a gravação falhar). Em `EventoScroll::Erro`, a UI reverte para o último estado confirmado.
3. **Legenda do modo em uso** (FR-008, FR-009):
   - Quando `ModoScroll::PeloAplicativo`:
     `"Pelo aplicativo — a roda volta a funcionar quando o app é encerrado"` *(nota: refina o texto `"quando o app é fechado"` de `DESIGN.md §6.6` para refletir FR-008/FR-010 com bandeja do sistema)*
   - Quando `ModoScroll::PeloHeadset`:
     `"Pelo headset"`

### Estados de Habilitação e Mensagens Acionáveis

| Condição | Estado do Cartão | Mensagem exibida |
|---|---|---|
| `Conectado` + `Disponivel` | Opacidade `100%`, interruptor ativo | Legenda do modo em uso |
| Fora de `Conectado` (desligado, não encontrado, sem permissão HID, ocupado) | Opacidade `40%`, interruptor desabilitado (FR-011) | Sem erro extra (estado já visível no chip de conexão) |
| `Conectado` + `Indisponivel(PlataformaSemSuporte)` (ex.: Windows) | Opacidade `40%`, interruptor desabilitado | `"Indisponível no Windows sem privilégios de administrador — use o controle de volume do aplicativo."` (`COR_AVISO`) |
| `Conectado` + `Indisponivel(SemPermissao)` (Linux sem regra `udev`) | Opacidade `40%`, interruptor desabilitado | `"Sem permissão para bloquear a roda — atualize e recarregue a regra udev 70-hxcf.rules."` (`COR_ERRO`) |
| `Conectado` + `Indisponivel(DispositivoNaoEncontrado)` | Opacidade `40%`, interruptor desabilitado | `"Controle de roda do headset não encontrado — reconecte o receptor USB."` (`COR_AVISO`) |
| Falha ao aplicar/reaplicar (`EventoScroll::Erro`) | Reverte interruptor ao último estado confirmado (FR-012) | Mensagem acionável em `COR_ERRO`, sem repetir escrita automaticamente |

---

## 3. Bandeja do Sistema (FR-008, FR-010)

- Fechar a janela principal mantém o processo ativo na bandeja do sistema (quando disponível),
  preservando o bloqueio no modo `PeloAplicativo`.
- O menu da bandeja oferece `"Abrir HXCF"` e `"Sair"`.
- Clicar em `"Sair"` chama `controle_scroll.encerrar()` para liberar o `EVIOCGRAB` antes de finalizar
  o processo, restaurando imediatamente a roda de volume.

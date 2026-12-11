# Quickstart de Validação: Habilitar/Desabilitar Scroll

**Feature**: `005-scroll-toggle` | **Data**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

---

## 1. Verificação Automatizada (sem hardware, Windows e Linux)

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Todos os testes unitários e de integração (`monitor_scroll`, parsing sysfs/bitmask `EV_KEY`,
`Preferencias` e `BloqueadorScrollSimulado`) devem passar sem headset conectado.

---

## 2. Pré-requisitos para Teste Manual em Hardware Real (Linux)

1. Atualize a regra `udev` para incluir acesso `uaccess` ao dispositivo de entrada do headset:
   ```bash
   sudo cp empacotamento/linux/70-hxcf.rules /etc/udev/rules.d/
   sudo udevadm control --reload-rules
   sudo udevadm trigger
   ```
2. Reconecte o receptor USB do HyperX Cloud Flight (ou faça logout/login se necessário) e execute o
   aplicativo **sem `sudo`**:
   ```bash
   cargo run -p hxcf-aplicativo
   ```

---

## 3. Cenários de Validação Manual

### Cenário A — Ativação experimental e US1 (Desabilitar e reabilitar a roda)
1. Com o headset conectado e a opção experimental desligada por padrão, confirme que o cartão **Scroll** não aparece (FR-004).
2. Ative a opção experimental nas configurações: confirme que o cartão **Scroll** aparece com o chip `Experimental` e a legenda `"Pelo aplicativo — a roda volta a funcionar quando o app é encerrado"` (FR-008, FR-009).
3. Ative o interruptor para desabilitar o scroll.
4. **SC-001**: Gire a roda física do headset por 1 minuto (para cima e para baixo) e confirme que **0%** dos giros alteram o volume do headset ou de qualquer outro dispositivo (FR-002).
5. **Isolamento (FR-002)**: Pressione as teclas de volume do teclado e confirme que continuam funcionando normalmente.
6. **Volume pelo app**: Ajuste o slider do cartão **Volume** (feature 003) e confirme que o volume continua respondendo normalmente.
7. Desative o interruptor de scroll e confirme que a roda física volta a alterar o volume.

### Cenário B — US2 e SC-002 (Reconexão e reinício)
1. Deixe o scroll desabilitado.
2. Desligue o headset (ou desconecte o receptor USB) e ligue/reconecte novamente.
3. Confirme que, em até **5 segundos** após ficar `"Conectado"`, o scroll volta a ficar desabilitado (SC-002).
4. Feche a janela principal (minimizando para a bandeja) e confirme que o scroll continua desabilitado (FR-010).
5. Reabra o app pelo ícone da bandeja, clique em `"Sair"` no menu da bandeja e confirme que a roda volta a funcionar imediatamente (FR-008).
6. Abra o app novamente e confirme que o scroll volta a ficar desabilitado automaticamente (FR-003).

### Cenário C — SC-003 (Desativar e reativar opção experimental)
1. Com o scroll desabilitado, desmarque a opção experimental nas configurações.
2. Confirme que o cartão **Scroll** desaparece e a roda volta a funcionar imediatamente sem reiniciar o headset (SC-003).
3. Marque novamente a opção experimental e confirme que a escolha salva (`desabilitado`) é restaurada automaticamente (FR-005).

### Cenário D — Limitação declarada no Windows
1. Execute `cargo run -p hxcf-aplicativo` no Windows 10/11 com o headset conectado e ative a opção experimental.
2. Confirme que o cartão **Scroll** aparece com o interruptor desabilitado (opacidade 40%) e exibe o aviso claro e acionável explicando que o modo alternativo não está disponível no Windows sem privilégios de administrador (FR-007).

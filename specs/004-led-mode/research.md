# Pesquisa (Fase 0): Modo do LED

**Feature**: `004-led-mode` | **Data**: 2026-12-10 | **Spec**: [spec.md](./spec.md)

Fontes públicas consultadas: `S1`–`S3` descritas em
[specs/001-device-connection/research.md](../001-device-connection/research.md) (R13) e busca web
por documentação de protocolo HID do HyperX Cloud Flight (`0x0951:0x16C4` e `0x0951:0x1723`).

---

## R1. Comando de escrita do LED

- **Achado**: nenhuma fonte (`S1`–`S3`) documenta comando de escrita para alterar o modo do LED no
  HyperX Cloud Flight. A busca web também não encontrou fonte pública reproduzível com formato de
  pacote (apenas menções não verificáveis sobre o NGENUITY, que não atendem ao Princípio III da
  constituição).
- **Decision**: **nenhuma escrita** será enviada ao headset (FR-005 e Constituição III: proibido
  enviar comando cujo formato não esteja documentado e verificado em hardware real).
- **Alternatives considered**: testar escritas exploratórias ou pacotes adivinhados no receptor —
  rejeitado por violar o Princípio III (Segurança do Dispositivo).

---

## R2. Relatório espontâneo ao trocar o modo pelo botão

- **Verificação em hardware** (2026-12-10, Windows 11, VID `0x0951`, PID `0x1723`):
  - Teste executado: `observa_eventos_de_energia_por_2_minutos` em
    `crates/hxcf-nucleo/tests/hardware.rs` (captura passiva, somente leitura, 2 minutos).
  - Coleções ouvidas simultaneamente: `000C/0001`, `FFC0/0001`, `FF90/0303`, `FF00/0001`.
  - Ação durante a captura: o usuário apertou rapidamente o botão físico de ligar várias vezes e
    confirmou visualmente que o LED trocou de modo a cada toque.
  - Resultado: **nenhum relatório** foi recebido em nenhuma das 4 coleções.
- **Nota sobre `0x16C4`**: o PID `0x16C4` não foi testado por indisponibilidade desse receptor;
  nenhuma fonte (`S1`–`S3`) indica comportamento diferente para eventos de LED.
- **Decision**: não existe relatório espontâneo informando a troca de modo do LED no PID
  `0x1723`.

---

## R3. Modo do LED na resposta de status (`21 FF 05`)

- **Verificação em hardware** (2026-12-10, Windows 11, VID `0x0951`, PID `0x1723`):
  - Teste executado: `sonda_colecao_ff90_do_receptor_novo` em
    `crates/hxcf-nucleo/tests/hardware.rs`, enviando a consulta documentada `21 FF 05` uma vez
    para cada modo físico do LED:

    | Modo do LED | Resposta recebida (20 bytes em `FF90/0303`) | Leitura de tensão |
    |---|---|---|
    | Fixo | `21 FF 05 0F 1D 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00` | 3869 mV |
    | Pulsando | `21 FF 05 0F 1D 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00` | 3869 mV |
    | Desligado | `21 FF 05 0F 52 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00` | 3922 mV |

  - Análise: apenas os bytes 3–4 (tensão em milivolts, big-endian) variam; os bytes 5–19 permanecem
    `00` nos três modos. Fixo e Pulsando retornam exatamente os mesmos bytes.
  - Observação: a tensão medida sobe ligeiramente com o LED desligado devido ao menor consumo de
    corrente, o que não identifica o modo e é irrelevante para esta feature.
- **Decision**: a resposta de status não informa o modo do LED.

---

## R4. Decisão da feature e condições para reabrir

- **Decision**: **Feature 004 cancelada**, conforme previsto nas *Assumptions* de
  [spec.md](./spec.md) ("é cancelada se nem a leitura for possível") e nas regras FR-002 e FR-005.
  Não há código nem interface de usuário a implementar.
- **Alternatives considered**:
  - *Exibir cartão informativo ("Troque o modo do LED pelo botão de ligar")*: rejeitado — fora da
    spec e sem valor funcional para o usuário.
  - *Manter a feature em estado "Bloqueada" aguardando comando*: rejeitado pelo usuário em
    2026-12-10 em favor do cancelamento formal com evidência registrada.
  - *Capturar tráfego USB do software oficial*: fora do escopo atual; pode servir para reabrir a
    feature no futuro caso revele protocolo documentável e seguro.
- **Condições para reabrir**:
  1. Surgir fonte pública documentada ou captura reproduzível de comando de escrita de LED **com
     resposta/relato de confirmação do headset** (FR-002), ou relatório HID que informe o modo
     atual;
  2. Registrar a evidência e os vetores de bytes aqui neste `research.md`;
  3. Reexecutar `/speckit-specify` / `/speckit-plan` para a feature `004-led-mode`.

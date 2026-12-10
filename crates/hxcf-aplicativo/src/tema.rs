//! Tokens do DESIGN.md. Sem desfoque real no egui, o vidro usa o fallback opaco (DESIGN.md §7).

use eframe::egui::{Color32, Theme};

use crate::mensagens::Tom;

pub const VERMELHO_700: Color32 = Color32::from_rgb(0xD3, 0x2F, 0x2F);
/// `COR_PRIMARIA_FORTE`: preenchimento do anel de bateria (igual nos dois temas).
pub const VERMELHO_500: Color32 = Color32::from_rgb(0xF4, 0x43, 0x36);
/// Brilho do anel, a 30% (DESIGN.md §6.3).
pub const BRILHO_ANEL: Color32 = alfa(0xFF, 0x52, 0x52, 77);
/// Realce de foco acessível (DESIGN.md §8).
pub const VERMELHO_A200: Color32 = Color32::from_rgb(0xFF, 0x52, 0x52);
/// Alerta crítico: bateria ≤ 5%.
pub const VERMELHO_A400: Color32 = Color32::from_rgb(0xFF, 0x17, 0x44);

pub const RAIO_CARTAO: u8 = 20;
pub const RAIO_CONTROLE: u8 = 12;
pub const RAIO_CHIP: u8 = 255;
pub const ESPACO_2: i8 = 8;
pub const ESPACO_3: i8 = 12;
pub const ESPACO_4: i8 = 16;
pub const MARGEM_JANELA: i8 = 24;
pub const INTERVALO_CARTOES: f32 = 16.0;

pub const TEXTO_TITULO: f32 = 20.0;
pub const TEXTO_SUBTITULO: f32 = 15.0;
pub const TEXTO_CORPO: f32 = 14.0;
pub const TEXTO_ROTULO: f32 = 13.0;
pub const TEXTO_LEGENDA: f32 = 12.0;
/// Porcentagem de bateria (DESIGN.md: 48 px).
pub const TEXTO_DESTAQUE: f32 = 48.0;

pub const DIAMETRO_ANEL: f32 = 150.0;
pub const ESPESSURA_ANEL: f32 = 8.0;

pub const ALTURA_TRILHA_VOLUME: f32 = 6.0;
pub const DIAMETRO_ALCA_VOLUME: f32 = 20.0;
pub const OPACIDADE_DESABILITADO: f32 = 0.40;
pub const LARGURA_VALOR_VOLUME: f32 = 44.0;
pub const TAMANHO_BOTAO_MUDO: f32 = 40.0;
pub const ESPESSURA_FOCO: f32 = 2.0;
pub const AFASTAMENTO_FOCO: f32 = 2.0;

pub const LARGURA_JANELA: f32 = 380.0;
pub const ALTURA_MINIMA_JANELA: f32 = 560.0;

/// Cores com alfa já pré-multiplicado (`Color32` só aceita assim em `const`).
const fn alfa(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(multiplicar(r, a), multiplicar(g, a), multiplicar(b, a), a)
}

const fn multiplicar(c: u8, a: u8) -> u8 {
    ((c as u16 * a as u16 + 127) / 255) as u8
}

pub struct Paleta {
    pub fundo_base: Color32,
    pub mancha_1: Color32,
    pub mancha_2: Color32,
    pub vidro: Color32,
    pub vidro_elevado: Color32,
    pub borda_vidro: Color32,
    pub texto: Color32,
    pub texto_secundario: Color32,
    pub texto_desabilitado: Color32,
    pub sucesso: Color32,
    pub aviso: Color32,
    pub erro: Color32,
    pub sombra: Color32,
}

pub const ESCURO: Paleta = Paleta {
    fundo_base: Color32::from_rgb(0x12, 0x08, 0x09),
    mancha_1: alfa(0xB7, 0x1C, 0x1C, 140),
    mancha_2: alfa(0xF4, 0x43, 0x36, 89),
    vidro: Color32::from_rgb(0x2A, 0x14, 0x16),
    vidro_elevado: Color32::from_rgb(0x3A, 0x1C, 0x1F),
    borda_vidro: alfa(255, 255, 255, 46),
    texto: Color32::WHITE,
    texto_secundario: alfa(255, 255, 255, 184),
    texto_desabilitado: alfa(255, 255, 255, 102),
    sucesso: Color32::from_rgb(0x66, 0xBB, 0x6A),
    aviso: Color32::from_rgb(0xFF, 0xB7, 0x4D),
    erro: Color32::from_rgb(0xFF, 0x52, 0x52),
    sombra: alfa(0, 0, 0, 89),
};

pub const CLARO: Paleta = Paleta {
    fundo_base: Color32::from_rgb(0xFF, 0xF5, 0xF5),
    mancha_1: alfa(0xFF, 0x8A, 0x80, 115),
    mancha_2: alfa(0xFF, 0xCD, 0xD2, 153),
    vidro: Color32::WHITE,
    vidro_elevado: Color32::from_rgb(0xFF, 0xF5, 0xF5),
    borda_vidro: alfa(0x1A, 0x0E, 0x0F, 40),
    texto: Color32::from_rgb(0x1A, 0x0E, 0x0F),
    texto_secundario: alfa(0x1A, 0x0E, 0x0F, 179),
    texto_desabilitado: alfa(0x1A, 0x0E, 0x0F, 97),
    sucesso: Color32::from_rgb(0x2E, 0x7D, 0x32),
    aviso: Color32::from_rgb(0xE6, 0x51, 0x00),
    erro: Color32::from_rgb(0xC6, 0x28, 0x28),
    sombra: alfa(0xB7, 0x1C, 0x1C, 31),
};

pub fn paleta(tema: Theme) -> &'static Paleta {
    match tema {
        Theme::Dark => &ESCURO,
        Theme::Light => &CLARO,
    }
}

impl Paleta {
    pub fn cor(&self, tom: Tom) -> Color32 {
        match tom {
            Tom::Sucesso => self.sucesso,
            Tom::Aviso => self.aviso,
            Tom::Erro => self.erro,
            Tom::Desabilitado => self.texto_desabilitado,
        }
    }
}

//! Ícone da janela desenhado em código.
//!
//! Sem arquivo binário embutido: a mira é pintada por software no início da
//! execução, então o ícone acompanha a paleta do app e funciona em qualquer
//! sistema operacional. A mesma arte gera o `icon.ico` do atalho do Windows em
//! `tools/make-icon.ps1` (usado pelo `install.ps1`).

use eframe::egui::{Color32, IconData};

/// Cores do ícone (mesma paleta da interface).
const FUNDO: [f32; 3] = [18.0, 22.0, 28.0];
const ANEL: [f32; 3] = [52.0, 62.0, 76.0];
const ACCENT: [f32; 3] = [245.0, 166.0, 35.0];

/// Cor de um ponto no espaço normalizado de 256×256 (mira do CS2 Coach).
///
/// `None` significa transparente (fora do disco).
fn cor_em(x: f32, y: f32) -> Option<[f32; 3]> {
    let (dx, dy) = (x - 128.0, y - 128.0);
    let dist = (dx * dx + dy * dy).sqrt();

    // Barras da mira: vão central de 26, comprimento 78, espessura 14.
    let barra_h = dy.abs() <= 7.0 && ((24.0..=102.0).contains(&x) || (154.0..=232.0).contains(&x));
    let barra_v = dx.abs() <= 7.0 && ((24.0..=102.0).contains(&y) || (154.0..=232.0).contains(&y));
    if barra_h || barra_v || dist <= 6.0 {
        return Some(ACCENT);
    }
    if dist <= 122.0 {
        return Some(if dist >= 119.0 { ANEL } else { FUNDO });
    }
    None
}

/// Desenha o ícone como RGBA8888, linha a linha (formato do `IconData`).
///
/// Usa supersampling 3×3 para as bordas do disco e das barras não ficarem
/// serrilhadas — o mesmo resultado do `.ico` gerado pelo script.
pub fn rgba(size: u32) -> Vec<u8> {
    const AMOSTRAS: u32 = 3;
    let total = (AMOSTRAS * AMOSTRAS) as f32;
    let escala = 256.0 / size as f32;
    let mut out = Vec::with_capacity((size * size * 4) as usize);

    for py in 0..size {
        for px in 0..size {
            let (mut r, mut g, mut b, mut a) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for sy in 0..AMOSTRAS {
                for sx in 0..AMOSTRAS {
                    let x = (px as f32 + (sx as f32 + 0.5) / AMOSTRAS as f32) * escala;
                    let y = (py as f32 + (sy as f32 + 0.5) / AMOSTRAS as f32) * escala;
                    if let Some([cr, cg, cb]) = cor_em(x, y) {
                        r += cr;
                        g += cg;
                        b += cb;
                        a += 1.0;
                    }
                }
            }
            if a <= 0.0 {
                out.extend_from_slice(&[0, 0, 0, 0]);
            } else {
                out.push((r / a).round() as u8);
                out.push((g / a).round() as u8);
                out.push((b / a).round() as u8);
                out.push((a / total * 255.0).round() as u8);
            }
        }
    }
    out
}

/// Ícone pronto para `ViewportBuilder::with_icon`.
pub fn icon_data(size: u32) -> IconData {
    IconData {
        rgba: rgba(size),
        width: size,
        height: size,
    }
}

/// Só a cor da mira, para o teste conferir a paleta sem olhar pixel a pixel.
pub fn accent() -> Color32 {
    Color32::from_rgb(ACCENT[0] as u8, ACCENT[1] as u8, ACCENT[2] as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gera_rgba_do_tamanho_pedido() {
        let px = rgba(32);
        assert_eq!(px.len(), 32 * 32 * 4);
        assert_eq!(icon_data(64).rgba.len(), 64 * 64 * 4);
        assert_eq!(icon_data(64).width, 64);
    }

    #[test]
    fn cantos_transparentes_e_centro_com_a_cor_de_destaque() {
        // Nos tamanhos pequenos o antialiasing mistura as bordas: a conferencia
        // exata de cor e feita em 256 px, onde 1 pixel = 1 unidade da arte.
        let px = rgba(256);
        let pixel = |x: usize, y: usize| {
            let i = (y * 256 + x) * 4;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };

        // Fora do disco: transparente.
        assert_eq!(pixel(0, 0)[3], 0);
        assert_eq!(pixel(255, 255)[3], 0);
        // Dentro do disco, longe da mira: fundo escuro opaco.
        assert_eq!(pixel(80, 80)[3], 255);
        assert!(pixel(80, 80)[0] < 60);
        // Centro e barra: dourado puro.
        assert_eq!(pixel(128, 128), [245, 166, 35, 255]);
        assert_eq!(pixel(60, 128), [245, 166, 35, 255]);
        assert_eq!(accent(), Color32::from_rgb(245, 166, 35));
    }

    #[test]
    fn topo_e_base_da_mira_sao_pintados() {
        let size = 64usize;
        let px = rgba(size as u32);
        let opaco = |x: usize, y: usize| px[(y * size + x) * 4 + 3] > 0;
        // Linha vertical no centro, perto do topo do disco.
        assert!(opaco(size / 2, 10));
        assert!(opaco(size / 2, size - 11));
        // Meio da lateral esquerda do anel.
        assert!(opaco(2, size / 2));
    }
}

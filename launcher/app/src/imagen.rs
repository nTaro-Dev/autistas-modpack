/// Descomprime un PNG a RGBA.
pub fn png(bytes: &[u8]) -> Option<(Vec<u8>, usize, usize)> {
    let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
    d.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
    let mut r = d.read_info().ok()?;
    let mut v = vec![0; r.output_buffer_size()?];
    let i = r.next_frame(&mut v).ok()?;
    let (w, h) = (i.width as usize, i.height as usize);
    (i.color_type == png::ColorType::Rgba && v.len() >= w * h * 4).then_some((v, w, h))
}

/// Cara de una skin de Minecraft, con la capa del sombrero encima: 8×8 píxeles.
pub fn cara(bytes: &[u8]) -> Option<[u32; 64]> {
    let (v, w, h) = png(bytes)?;
    if w < 64 || h < w / 4 { return None; }
    let e = w / 64;
    let lee = |x: usize, y: usize| {
        let p = &v[(y * e * w + x * e) * 4..][..4];
        ((p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32, p[3])
    };
    Some(std::array::from_fn(|i| {
        let (x, y) = (i % 8, 8 + i / 8);
        let (sombrero, alfa) = lee(40 + x, y);
        if alfa > 127 { sombrero } else { lee(8 + x, y).0 }
    }))
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn cara_con_sombrero() {
        let mut px = vec![0u8; 64 * 64 * 4];
        for y in 8..16 { for x in 8..16 { px[(y * 64 + x) * 4..][..4].copy_from_slice(&[200, 100, 50, 255]); } }
        px[(8 * 64 + 40) * 4..][..4].copy_from_slice(&[1, 2, 3, 255]);
        let mut v = vec![];
        let mut e = png::Encoder::new(&mut v, 64, 64);
        e.set_color(png::ColorType::Rgba);
        e.write_header().unwrap().write_image_data(&px).unwrap();
        let c = super::cara(&v).unwrap();
        assert_eq!((c[0], c[1], c[63]), (0x010203, 0xc86432, 0xc86432));
        assert!(super::cara(b"no es un png").is_none());
    }
}

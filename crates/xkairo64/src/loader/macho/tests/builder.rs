//! Monta, byte a byte, os arquivos Mach-O dos testes.

/// Onde as instruções ficam no arquivo.
pub const CODE_OFFSET: u64 = 0x800;
pub const FILE_SIZE: u64 = 0x900;
pub const BASE: u64 = 0x1_0000_0000;

/// Um `LC_SEGMENT_64`.
#[derive(Clone)]
pub struct SegmentSpec {
    pub address: u64,
    pub size: u64,
    pub file_offset: u64,
    pub file_size: u64,
    pub protection: u32,
    pub flags: u32,
    /// Nome, endereço e tamanho de cada seção.
    pub sections: Vec<(&'static str, u64, u64)>,
    /// Para mentir sobre a quantidade de seções.
    pub section_count: Option<u32>,
}

impl SegmentSpec {
    pub fn new(address: u64, size: u64, protection: u32) -> Self {
        Self {
            address,
            size,
            file_offset: 0,
            file_size: 0,
            protection,
            flags: 0,
            sections: Vec::new(),
            section_count: None,
        }
    }

    fn command(&self) -> Vec<u8> {
        let mut body = name("__SEG").to_vec();
        for value in [self.address, self.size, self.file_offset, self.file_size] {
            body.extend(value.to_le_bytes());
        }
        let count = self.section_count.unwrap_or(self.sections.len() as u32);
        for value in [7, self.protection, count, self.flags] {
            body.extend(value.to_le_bytes());
        }
        for &(section, address, size) in &self.sections {
            body.extend(name(section));
            body.extend(name("__SEG"));
            body.extend(address.to_le_bytes());
            body.extend(size.to_le_bytes());
            body.extend([0; 32]);
        }
        command(0x19, &body)
    }
}

fn name(text: &str) -> [u8; 16] {
    let mut bytes = [0; 16];
    bytes[..text.len()].copy_from_slice(text.as_bytes());
    bytes
}

/// Um comando de carga com o `cmdsize` certo.
pub fn command(number: u32, body: &[u8]) -> Vec<u8> {
    let size = 8 + body.len() as u32;
    [&number.to_le_bytes()[..], &size.to_le_bytes(), body].concat()
}

/// Um executável mínimo e válido: `__PAGEZERO`, `__TEXT` com um `RET` e `LC_MAIN`.
pub struct Builder {
    pub cpu_type: u32,
    pub cpu_subtype: u32,
    pub file_type: u32,
    pub segments: Vec<SegmentSpec>,
    pub entry: Option<u64>,
    pub extra: Vec<Vec<u8>>,
    pub code: Vec<u32>,
    /// Bytes gravados em posições do arquivo, que cresce se preciso.
    pub patches: Vec<(u64, Vec<u8>)>,
}

impl Builder {
    pub fn new() -> Self {
        let mut text = SegmentSpec::new(BASE, 0x4000, 5);
        text.file_size = FILE_SIZE;
        text.sections = vec![("__text", BASE + CODE_OFFSET, 4)];
        Self {
            cpu_type: 0x0100_000C,
            cpu_subtype: 0,
            file_type: 2,
            segments: vec![SegmentSpec::new(0, BASE, 0), text],
            entry: Some(CODE_OFFSET),
            extra: Vec::new(),
            code: vec![0xD65F_03C0], // ret
            patches: Vec::new(),
        }
    }

    /// O segmento `__TEXT`, o segundo.
    pub fn text(&mut self) -> &mut SegmentSpec {
        &mut self.segments[1]
    }

    pub fn build(&self) -> Vec<u8> {
        let mut commands: Vec<Vec<u8>> = self.segments.iter().map(SegmentSpec::command).collect();
        if let Some(entry) = self.entry {
            let body = [entry.to_le_bytes(), 0_u64.to_le_bytes()].concat();
            commands.push(command(0x8000_0028, &body));
        }
        commands.extend(self.extra.clone());
        let size: usize = commands.iter().map(Vec::len).sum();
        let header = [
            0xFEED_FACF,
            self.cpu_type,
            self.cpu_subtype,
            self.file_type,
            commands.len() as u32,
            size as u32,
            0,
            0,
        ];
        let mut file: Vec<u8> = header
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect();
        file.extend(commands.concat());
        assert!(file.len() <= CODE_OFFSET as usize, "comandos demais");
        file.resize(FILE_SIZE as usize, 0);
        let code: Vec<u8> = self
            .code
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        file[CODE_OFFSET as usize..][..code.len()].copy_from_slice(&code);
        for (offset, bytes) in &self.patches {
            let start = *offset as usize;
            file.resize(file.len().max(start + bytes.len()), 0);
            file[start..][..bytes.len()].copy_from_slice(bytes);
        }
        file
    }
}

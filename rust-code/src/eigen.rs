#[derive(Debug, Clone, Default, Copy, serde::Serialize, serde::Deserialize)]
pub struct Eigenvalue {
    pub real: f64,
    pub imaginary: f64,
}

impl Eigenvalue {
    pub fn new(real: f64, imaginary: f64) -> Self {
        Self { real, imaginary }
    }

    pub fn only_real(real: f64) -> Self {
        Self {
            real,
            ..Default::default()
        }
    }

    pub fn only_imaginary(imaginary: f64) -> Self {
        Self {
            imaginary,
            ..Default::default()
        }
    }
}

pub struct Sample
{
    pub input: Vec<f32>,
    pub expected: bool,
}

impl Sample {
    pub fn x(&self) -> f32 {
        self.input[0]
    }

    pub fn y(&self) -> f32 {
        self.input[1]
    }
}
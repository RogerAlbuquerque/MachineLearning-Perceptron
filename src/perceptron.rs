pub struct Perceptron {
    pub weights: Vec<f32>,
    pub bias: f32,
    pub learning_rate: f32,
}

impl Perceptron {
    pub fn new(input_count: usize) -> Self {
        Self {
            weights: vec![0.0; input_count],
            bias: 0.0,
            learning_rate: 0.1,
        }
    }
}

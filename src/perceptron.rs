use rand::Rng;
pub struct Perceptron {
    pub weights: Vec<f32>,
    pub bias: f32,
    pub learning_rate: f32,
}

impl Perceptron {
    pub fn new(input_count: usize) -> Self {
        Self {
            weights: vec![1.0, 0.5],
            bias: 0.0,
            learning_rate: 0.1,
        }
    }

    pub fn new_random(input_count: usize) -> Self {
        let mut rng = rand::rng();

        let weights = (0..input_count)
            .map(|_| rng.random_range(-1.0..=1.0))
            .collect();

        // let bias = rng.random_range(-1.0..=1.0);

        Self {
            weights,
            bias:0.0,
            learning_rate: 0.1,
        }
    }

    pub fn calculate_y(&self, x: f32) -> Option<f32> {
        if self.weights[1] == 0.0 {
            return None;
        }

        Some((-self.weights[0] * x - self.bias) / self.weights[1])
    }

    pub fn predict(&self, inputs: &[f32]) -> bool {
        false
    }

    pub fn activation(&self, inputs: &[f32]) -> f32 {
        10.0
    }
}

use super::sample::Sample;
// use
pub struct Dataset {
    pub samples: Vec<Sample>,
}

impl Dataset {
    pub fn and() -> Self {
        Self {
            samples: vec![
                Sample {
                    input: vec![0.0, 0.0],
                    expected: false,
                },
                Sample {
                    input: vec![0.0, 1.0],
                    expected: false,
                },
                Sample {
                    input: vec![1.0, 0.0],
                    expected: false,
                },
                Sample {
                    input: vec![1.0, 1.0],
                    expected: true,
                },
            ],
        }
    }

}

use super::dataset::Dataset;
use super::perceptron::Perceptron;

pub struct Experiment<'a> {
    pub perceptron: &'a Perceptron,
    pub dataset: &'a Dataset,
}
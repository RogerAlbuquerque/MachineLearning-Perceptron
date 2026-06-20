mod dataset;
mod perceptron;
mod sample;

use dataset::Dataset;
use iced::event::{self, Event};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Event as KeyEvent, Key};
use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path, Stroke, Text};
use iced::widget::container;
use iced::{Color, Element, Length, Point, Rectangle, Subscription, Theme, mouse};
use perceptron::Perceptron;

struct App {
    perceptron: Perceptron,
    dataset: Dataset,
    // Substituídos m e n pelos parâmetros do Perceptron
    // w1: f32, // Peso da entrada x
    // w2: f32, // Peso da entrada y
    // b: f32,  // Vies (bias)
}

impl Default for App {
    fn default() -> Self {
        Self {
            perceptron: Perceptron::new(2),
            dataset: Dataset::and(),
            // w1: -0.5, // Inicializando valores que geram uma reta visível
            // w2: 1.0,
            // b: -20.0,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    EventoDoSistema(Event),
}

struct GraficoCartesiano<'a> {
    perceptron: &'a Perceptron,
    dataset: &'a Dataset,
    // w1: f32,
    // w2: f32,
    // b: f32,
}

pub fn main() -> iced::Result {
    iced::application("Plano Cartesiano com Iced", App::update, App::view)
        .subscription(App::subscription)
        .run()
}

impl App {
    fn subscription(&self) -> Subscription<Message> {
        event::listen().map(Message::EventoDoSistema)
    }

    fn update(&mut self, message: Message) {
        if let Message::EventoDoSistema(Event::Keyboard(KeyEvent::KeyPressed { key, .. })) = message
        {
            match key.as_ref() {
                // Modifica os pesos e o bias pelas setas do teclado
                Key::Named(Named::ArrowRight) => self.perceptron.weights[0] += 0.1,
                Key::Named(Named::ArrowLeft) => self.perceptron.weights[0] -= 0.1,
                Key::Character(text) if text == "a" => self.perceptron.weights[1] += 0.1,
                Key::Character(text) if text == "d" => self.perceptron.weights[1] -= 0.1,
                Key::Named(Named::ArrowUp) => self.perceptron.bias += 0.1,
                Key::Named(Named::ArrowDown) => self.perceptron.bias -= 0.1,
                _ => {}
            }
        }
    }

    fn view(&self) -> Element<Message> {
        let grafico = Canvas::new(GraficoCartesiano {
            perceptron: &self.perceptron,
            dataset: &self.dataset,
            // w1: self.w1,
            // w2: self.w2,
            // b: self.b,
        })
        .width(Length::Fill)
        .height(Length::Fill);

        container(grafico)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
            .into()
    }
}

impl<'a, Message> canvas::Program<Message> for GraficoCartesiano<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        let centro_x = bounds.width / 2.0;
        let centro_y = bounds.height / 2.0;

        // --- EIXOS ---
        let eixos = Path::new(|p| {
            p.move_to(Point::new(0.0, centro_y));
            p.line_to(Point::new(bounds.width, centro_y));
            p.move_to(Point::new(centro_x, 0.0));
            p.line_to(Point::new(centro_x, bounds.height));
        });
        frame.stroke(
            &eixos,
            Stroke::default()
                .with_color(Color::from_rgb8(180, 180, 180))
                .with_width(2.0),
        );

        // ######################################################################

        let pontos = Path::new(|p| {
            for sample in &self.dataset.samples {
                p.circle(
                    Point::new(
                        centro_x + (sample.x() * 250.0),
                        centro_y - (sample.y() * 250.0),
                    ),
                    5.0,
                );
            }
        });

        frame.fill(&pontos, Color::from_rgba8(0, 0, 255, 0.9));

        frame.stroke(
            &pontos,
            Stroke::default()
                .with_color(Color::from_rgb8(0, 0, 255))
                .with_width(2.0),
        );

        // ######################################################################
        // Texto informativo exibindo a fronteira de decisão do Perceptron
        frame.fill_text(Text {
            content: format!(
                "Fronteira do Perceptron: ({:.1})x + ({:.1})y + ({:.1}) = 0",
                self.perceptron.weights[0], self.perceptron.weights[1], self.perceptron.bias
            ),
            position: Point::new(10.0, 20.0),
            color: Color::BLACK,
            ..Default::default()
        });

        // --- RETA DE DECISÃO DO PERCEPTRON ---
        // Evita a divisão por zero caso o peso w2 seja nulo (reta perfeitamente vertical)
        // let converter_ponto = |x_mat: f32| -> Point {
        //     let y_mat = if self.perceptron.weights[1] != 0.0 {

        //     (-self.perceptron.weights[0] * x_mat - self.perceptron.bias) / self.perceptron.weights[1]

        //     } else {
        //         0.0
        //     };
        //     Point::new(centro_x + x_mat * 250.0, centro_y - y_mat * 250.0)
        // };

        // let ponto_inicio = converter_ponto(-200.0);
        // let ponto_fim = converter_ponto(200.0);

        let x1 = -0.1;
        let x2 = 0.1;
        if let (Some(y1), Some(y2)) = (
            self.perceptron.calculate_y(x1),
            self.perceptron.calculate_y(x2),
        ) {
            let ponto_inicio = Point::new(centro_x + -10.0 * 250.0, centro_y - y1 * 250.0);
            let ponto_fim = Point::new(centro_x + 10.0 * 250.0, centro_y - y2 * 250.0);
            let reta = Path::new(|p| {
                p.move_to(ponto_inicio);
                p.line_to(ponto_fim);
            });

            frame.stroke(
                &reta,
                Stroke::default()
                    .with_color(Color::from_rgb8(0, 100, 250))
                    .with_width(3.0),
            );
        };

        // Desenha a fronteira de decisão em Azul

        vec![frame.into_geometry()]
    }
}

mod scene;

use scene::Scene;

use iced::widget::{center, column, row, shader, slider, text};
use iced::{Center, Color, Element, Fill, Subscription};
use iced::{Event, Point, event, mouse};

fn main() -> iced::Result {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    iced::application(App::new, App::update, App::view)
        .subscription(App::subscription)
        .run()
}

struct App {
    scene: Scene,
    rotating_camera: bool,
    last_cursor_position: Option<Point>,
}

#[derive(Debug, Clone)]
enum Message {
    LightColorChanged(Color),
    Event(Event),
}

impl App {
    fn new() -> Self {
        Self {
            scene: Scene::new(),
            rotating_camera: false,
            last_cursor_position: None,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::LightColorChanged(color) => {
                self.scene.light_color = color;
            }
            Message::Event(event) => {
                if let Event::Mouse(mouse_event) = event {
                    match mouse_event {
                        mouse::Event::ButtonPressed(mouse::Button::Middle) => {
                            self.rotating_camera = true;
                            self.last_cursor_position = None;
                        }
                        mouse::Event::ButtonReleased(mouse::Button::Middle) => {
                            self.rotating_camera = false;
                            self.last_cursor_position = None;
                        }
                        mouse::Event::CursorMoved { position } => {
                            if self.rotating_camera {
                                if let Some(last) = self.last_cursor_position {
                                    let delta =  last - position;

                                    // Mouse dragging right -> yaw +, dragging up -> pitch +
                                    let sensitivity = 0.005;
                                    self.scene
                                        .camera
                                        .orbit(delta.x * sensitivity, -delta.y * sensitivity);
                                }

                                self.last_cursor_position = Some(position);
                            }
                        }
                        mouse::Event::WheelScrolled { delta } => {
                            let zoom_delta = match delta {
                                mouse::ScrollDelta::Lines { y, .. } => y * 0.25,
                                mouse::ScrollDelta::Pixels { y, .. } => y / 100.0,
                            };

                            self.scene.camera.zoom(zoom_delta);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let bottom_controls = row![
            control(
                "R",
                slider(0.0..=1.0, self.scene.light_color.r, move |r| {
                    Message::LightColorChanged(Color {
                        r,
                        ..self.scene.light_color
                    })
                })
                .step(0.01)
                .width(100)
            ),
            control(
                "G",
                slider(0.0..=1.0, self.scene.light_color.g, move |g| {
                    Message::LightColorChanged(Color {
                        g,
                        ..self.scene.light_color
                    })
                })
                .step(0.01)
                .width(100)
            ),
            control(
                "B",
                slider(0.0..=1.0, self.scene.light_color.b, move |b| {
                    Message::LightColorChanged(Color {
                        b,
                        ..self.scene.light_color
                    })
                })
                .step(0.01)
                .width(100)
            )
        ]
        .spacing(40);

        let controls = column![bottom_controls,]
            .spacing(10)
            .padding(20)
            .align_x(Center);

        center(column![shader(&self.scene).width(Fill).height(Fill), controls].align_x(Center))
            .into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            event::listen().map(Message::Event),
        ])
    }
}

fn control<'a>(
    label: &'static str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![text(label), control.into()].spacing(10).into()
}

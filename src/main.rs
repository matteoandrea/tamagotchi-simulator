use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics_simulator::{OutputSettingsBuilder, SimulatorDisplay, Window};
use ui::Ui;

fn main() {
    let mut display = SimulatorDisplay::<Rgb565>::new(Ui::SCREEN_SIZE_SIMULATION);

    // 2. desenhar nele
    Ui::sun(&mut display).unwrap();

    // 3. mostrar na janela (escala 2x para ficar maior no monitor)
    let screen_settings = OutputSettingsBuilder::new().scale(2).build();
    Window::new("Exemplo: sol", &screen_settings).show_static(&display);
}

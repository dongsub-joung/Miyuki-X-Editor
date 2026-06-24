mod miyuki_gui;
mod miyuki_core;

fn main() {
    let miyuki_gui= Rc<RefCell<miyuki_gui::MiyukiGui::new()>>;

    loop{
        let miyuki_core= miyuki_core::MiyukiCore::new();
        miyuki_core.capturing(&miyuki_gui);
    }
}
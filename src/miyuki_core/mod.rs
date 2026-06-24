enum Languages{
    Japanese,
    English,
}

struct OnLine{
    line_number: usize,
    data: String,
}

struct MiyukiCore{
    language: Languages,

}

impl MiyukiCore{
    pub fn new(language: Languages) -> Self{
        self { language }
    }

    pub fn capturing(&self, gui: &miyuki_gui::MiyukiGui) -> Result<OnLine, Err> {
        let gui_data= gui::text_box.get_line_data()?; // @TODO Err handle
        
        let line_number= gui_data.0;
        let line_text= gui_data.1;

        let one_line= Online::new(line_number, line_text);

        // @TODO show a x-post on html 
        let x_post: XPost= one_line.handle_text_data()?; // @TODO Err handle
        
        gui.add_box_component();
        gui.show_x_post(x_post);
    }
}
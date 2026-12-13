// все стратегии включаются флагами из командной строки питона
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub exploration: f64,

    pub bridges: bool,
    pub ladders: bool,
    pub edge_templates: bool,

    pub rave: bool,
    pub rave_k: f64,
    pub threads: usize,
    pub threats: bool,
    pub dead_cells: bool,
    pub must_play: bool,

    pub swap_table: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            exploration: 0.5,
            bridges: false,
            ladders: false,
            edge_templates: false,
            rave: false,
            rave_k: 1000.0,
            threads: 1,
            threats: false,
            dead_cells: false,
            must_play: false,
            swap_table: false,
        }
    }
}

impl Options {
    pub fn any_pattern(&self) -> bool {
        self.bridges || self.ladders || self.edge_templates
    }
}

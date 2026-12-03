#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum SortingBy {
    #[default]
    Name,
    Size,
    Type,
    ModificationDate,
    CreationDate,
}

#[derive(Default)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub enum SortingOrder {
    #[default]
    Ascending,
    Descending,
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub show_hidden: bool,
    pub show_thumbnails: bool,
    pub show_checkboxes: bool,
    pub sorting: SortingBy,
    pub sorting_order: SortingOrder,
    pub folders_first: bool,
    pub hidden_first: bool,
    pub case_sensitive: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            show_hidden: false,
            show_thumbnails: true,
            show_checkboxes: true,
            sorting: SortingBy::Name,
            sorting_order: SortingOrder::Ascending,
            folders_first: true,
            hidden_first: true,
            case_sensitive: false,
        }
    }
}

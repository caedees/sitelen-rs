use crate::buffer::{Border, Style};
use crate::palette::Color;

#[derive(Clone, Copy)]
pub enum Length {
    Fill,
    Fixed(u16),
    Shrink,
}
impl From<u16> for Length {
    fn from(n: u16) -> Self {
        Length::Fixed(n)
    }
}

#[derive(Clone, Copy)]
pub enum Align {
    Start,
    Center,
    End,
}

pub enum Element<M> {
    Text(Text),
    Column(Column<M>),
    Row(Row<M>),
    Container(Container<M>),
    Input(Input<M>),
    Button(Button<M>),
    Spacer(Length),
    Rule(Color, Color),
}

pub struct Text {
    pub content: String,
    pub st: Style,
    pub align: Align,
    pub width: Length,
}
pub fn text(s: impl Into<String>) -> Text {
    Text {
        content: s.into(),
        st: Style::default(),
        align: Align::Start,
        width: Length::Shrink,
    }
}
impl Text {
    pub fn color(mut self, c: Color) -> Self {
        self.st.fg = Some(c);
        self
    }
    pub fn bold(mut self) -> Self {
        self.st.bold = true;
        self
    }
    pub fn align(mut self, a: Align) -> Self {
        self.align = a;
        self
    }
    pub fn width(mut self, l: impl Into<Length>) -> Self {
        self.width = l.into();
        self
    }
    pub fn center(self) -> Self {
        self.align(Align::Center).width(Length::Fill)
    }
}
impl<M> From<Text> for Element<M> {
    fn from(t: Text) -> Self {
        Element::Text(t)
    }
}

pub struct Column<M> {
    pub children: Vec<Element<M>>,
    pub spacing: u16,
    pub width: Length,
    pub height: Length,
    pub align: Align,
}
impl<M> Column<M> {
    pub fn new(children: Vec<Element<M>>) -> Self {
        Column {
            children,
            spacing: 0,
            width: Length::Fill,
            height: Length::Fill,
            align: Align::Start,
        }
    }
    pub fn spacing(mut self, n: u16) -> Self {
        self.spacing = n;
        self
    }
    pub fn width(mut self, l: impl Into<Length>) -> Self {
        self.width = l.into();
        self
    }
    pub fn height(mut self, l: impl Into<Length>) -> Self {
        self.height = l.into();
        self
    }
    pub fn align(mut self, a: Align) -> Self {
        self.align = a;
        self
    }
}
impl<M> From<Column<M>> for Element<M> {
    fn from(c: Column<M>) -> Self {
        Element::Column(c)
    }
}

pub struct Row<M> {
    pub children: Vec<Element<M>>,
    pub spacing: u16,
    pub width: Length,
    pub height: Length,
}
impl<M> Row<M> {
    pub fn new(children: Vec<Element<M>>) -> Self {
        Row {
            children,
            spacing: 0,
            width: Length::Fill,
            height: Length::Shrink,
        }
    }
    pub fn spacing(mut self, n: u16) -> Self {
        self.spacing = n;
        self
    }
    pub fn width(mut self, l: impl Into<Length>) -> Self {
        self.width = l.into();
        self
    }
    pub fn height(mut self, l: impl Into<Length>) -> Self {
        self.height = l.into();
        self
    }
}
impl<M> From<Row<M>> for Element<M> {
    fn from(r: Row<M>) -> Self {
        Element::Row(r)
    }
}

pub struct Container<M> {
    pub child: Box<Element<M>>,
    pub border: Option<Border>,
    pub padding: u16,
    pub title: Option<String>,
    pub width: Length,
    pub height: Length,
    pub center: bool,
}
pub fn container<M>(child: impl Into<Element<M>>) -> Container<M> {
    Container {
        child: Box::new(child.into()),
        border: None,
        padding: 0,
        title: None,
        width: Length::Fill,
        height: Length::Fill,
        center: false,
    }
}
impl<M> Container<M> {
    pub fn border(mut self, b: Border) -> Self {
        self.border = Some(b);
        self
    }
    pub fn padding(mut self, n: u16) -> Self {
        self.padding = n;
        self
    }
    pub fn title(mut self, t: impl Into<String>) -> Self {
        self.title = Some(t.into());
        self
    }
    pub fn width(mut self, l: impl Into<Length>) -> Self {
        self.width = l.into();
        self
    }
    pub fn height(mut self, l: impl Into<Length>) -> Self {
        self.height = l.into();
        self
    }
    pub fn center(mut self) -> Self {
        self.center = true;
        self
    }
}
impl<M> From<Container<M>> for Element<M> {
    fn from(c: Container<M>) -> Self {
        Element::Container(c)
    }
}

pub struct Input<M> {
    pub title: String,
    pub on_submit: Box<dyn Fn(String) -> M>,
    pub width: Length,
}
pub fn input<M>(title: impl Into<String>, on_submit: impl Fn(String) -> M + 'static) -> Input<M> {
    Input {
        title: title.into(),
        on_submit: Box::new(on_submit),
        width: Length::Fill,
    }
}
impl<M> Input<M> {
    pub fn width(mut self, l: impl Into<Length>) -> Self {
        self.width = l.into();
        self
    }
}
impl<M> From<Input<M>> for Element<M> {
    fn from(i: Input<M>) -> Self {
        Element::Input(i)
    }
}

pub struct Button<M> {
    pub label: String,
    pub key: String,
    pub message: M,
    pub st: Style,
}
pub fn button<M>(label: impl Into<String>, message: M) -> Button<M> {
    let label = label.into();
    Button {
        key: label.to_lowercase(),
        label,
        message,
        st: Style::default(),
    }
}
impl<M> Button<M> {
    pub fn key(mut self, k: impl Into<String>) -> Self {
        self.key = k.into();
        self
    }
    pub fn color(mut self, c: Color) -> Self {
        self.st.fg = Some(c);
        self
    }
    pub fn bold(mut self) -> Self {
        self.st.bold = true;
        self
    }
}
impl<M> From<Button<M>> for Element<M> {
    fn from(b: Button<M>) -> Self {
        Element::Button(b)
    }
}

pub fn spacer<M>(len: impl Into<Length>) -> Element<M> {
    Element::Spacer(len.into())
}
pub fn rule<M>(a: Color, b: Color) -> Element<M> {
    Element::Rule(a, b)
}

#[macro_export]
macro_rules! column {
    ($($e:expr),* $(,)?) => {
        $crate::widget::Column::new(vec![$($crate::widget::Element::from($e)),*])
    };
}
#[macro_export]
macro_rules! row {
    ($($e:expr),* $(,)?) => {
        $crate::widget::Row::new(vec![$($crate::widget::Element::from($e)),*])
    };
}

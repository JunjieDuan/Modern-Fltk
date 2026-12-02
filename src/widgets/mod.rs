pub mod accordion;
pub mod alert;
pub mod badge;
pub mod button;
pub mod canvas;
pub mod card;
pub mod charts;
pub mod checkbox;
pub mod codeblock;
pub mod colorpicker;
pub mod combobox;
pub mod command_palette;
pub mod composite;
pub mod datagrid;
pub mod datepicker;
pub mod dialog;
pub mod drawer;
pub mod extras;
pub mod filepicker;
pub mod flex;
pub mod form;
pub mod gauge;
pub mod grid;
pub mod hotkey;
pub mod image;
pub mod input;
pub mod listview;
pub mod loading;
pub mod markdown;
pub mod menu;
pub mod modal;
pub mod multiselect;
pub mod navigation;
pub mod number_input;
pub mod overlay;
pub mod popover;
pub mod progress;
pub mod radio;
pub mod rangeslider;
pub mod scroll;
pub mod segmented;
pub mod select;
pub mod separator;
pub mod sidebar;
pub mod slider;
pub mod split;
pub mod statcard;
pub mod statusbar;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod tag_input;
pub mod terminal;
pub mod text;
pub mod textarea;
pub mod timepicker;
pub mod titlebar;
pub mod tray;
pub mod treeview;
pub mod window;

use crate::error::MfltkResult;
use crate::runtime::WindowLifecycle;
use fltk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

use window::WindowNode;

pub type LeafRelayoutHook = Rc<dyn Fn(i32, i32, i32, i32)>;
pub type HeightForWidthFn = Rc<dyn Fn(i32) -> i32>;
pub type InvalidSetterFn = Rc<dyn Fn(bool)>;

/// Shared layout box constraints attached to every child widget or sub-container.
#[derive(Clone)]
pub struct LayoutConstraints {
    pub visible: bool,
    pub explicit_width: Option<i32>,
    pub explicit_height: Option<i32>,
    pub min_width: Option<i32>,
    pub max_width: Option<i32>,
    pub min_height: Option<i32>,
    pub max_height: Option<i32>,
    pub intrinsic_width: i32,
    pub intrinsic_height: i32,
    pub fill_main: bool,
    pub flex_grow: f32,
    pub col_span: usize,
    pub stretch_cross_by_default: bool,
    pub stretch_in_row: bool,
    pub height_for_width: Option<HeightForWidthFn>,
    pub set_invalid_hook: Option<InvalidSetterFn>,
}

impl LayoutConstraints {
    pub fn new(
        intrinsic_width: i32,
        intrinsic_height: i32,
        fill_main: bool,
        stretch_cross_by_default: bool,
    ) -> Self {
        Self {
            visible: true,
            explicit_width: None,
            explicit_height: None,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            intrinsic_width,
            intrinsic_height,
            fill_main,
            flex_grow: if fill_main { 1.0 } else { 0.0 },
            col_span: 1,
            stretch_cross_by_default,
            stretch_in_row: fill_main || intrinsic_height >= 64,
            height_for_width: None,
            set_invalid_hook: None,
        }
    }

    pub fn with_explicit_size(mut self, width: Option<i32>, height: Option<i32>) -> Self {
        self.explicit_width = width;
        self.explicit_height = height;
        self
    }

    pub fn clamp_width(&self, w: i32) -> i32 {
        let mut out = w;
        if let Some(lo) = self.min_width {
            out = out.max(lo);
        }
        if let Some(hi) = self.max_width {
            out = out.min(hi);
        }
        out.max(1)
    }

    pub fn clamp_height(&self, h: i32) -> i32 {
        let mut out = h;
        if let Some(lo) = self.min_height {
            out = out.max(lo);
        }
        if let Some(hi) = self.max_height {
            out = out.min(hi);
        }
        out.max(1)
    }

    pub fn effective_width(&self) -> i32 {
        self.clamp_width(self.explicit_width.unwrap_or(self.intrinsic_width))
    }

    pub fn effective_height(&self) -> i32 {
        self.clamp_height(self.explicit_height.unwrap_or(self.intrinsic_height))
    }

    pub fn effective_height_for_width(&self, avail_width: i32) -> i32 {
        if let Some(eh) = self.explicit_height {
            return self.clamp_height(eh);
        }
        if let Some(ref hfw) = self.height_for_width {
            return self.clamp_height(hfw(avail_width.max(1)));
        }
        self.effective_height()
    }
}

/// Schedules a clean double-buffered redraw up to the owning `Window` so `NoBox` rounded corners,
/// `Scroll` viewports, and tab transitions never leave ghost pixels or unclipped artifacts.
pub fn request_widget_redraw(w: &fltk::widget::Widget) {
    let mut wc = w.clone();
    if !wc.was_deleted() {
        wc.redraw();
        if let Some(mut win) = wc.top_window() {
            win.redraw();
        }
    }
}

/// Returns `true` only when `Focus` was triggered by keyboard navigation (`Tab` / key press),
/// implementing modern `:focus-visible` behavior instead of sticking focus rings on mouse clicks.
pub fn is_keyboard_focus_event() -> bool {
    matches!(
        fltk::app::event(),
        fltk::enums::Event::KeyDown | fltk::enums::Event::Shortcut
    )
}

/// Unified container protocol implemented by `Flex`, `Card`, `Grid`, `Scroll`, `Tabs`, and `Tab`.
pub trait ContainerNode {
    fn container_id(&self) -> u64;
    fn lifecycle(&self) -> Rc<WindowLifecycle>;
    fn surface_is_card(&self) -> bool;
    fn inherited_text_align(&self) -> Option<text::TextAlign> {
        None
    }
    fn as_tabs_controller(&self) -> Option<Rc<tabs::TabsController>> {
        None
    }
    fn as_accordion_controller(&self) -> Option<Rc<accordion::AccordionController>> {
        None
    }
    fn fltk_widget(&self) -> fltk::widget::Widget;
    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32);
    fn add_child(&self, child: ChildElement) -> MfltkResult<()>;
    fn request_relayout(&self);
}

#[derive(Clone)]
pub enum ChildElement {
    Leaf {
        widget: fltk::widget::Widget,
        constraints: Rc<RefCell<LayoutConstraints>>,
        relayout_hook: Option<LeafRelayoutHook>,
    },
    Container {
        node: Rc<dyn ContainerNode>,
        constraints: Rc<RefCell<LayoutConstraints>>,
    },
}

impl ChildElement {
    pub fn leaf(
        widget: fltk::widget::Widget,
        constraints: Rc<RefCell<LayoutConstraints>>,
    ) -> Self {
        Self::Leaf {
            widget,
            constraints,
            relayout_hook: None,
        }
    }

    pub fn leaf_with_hook(
        widget: fltk::widget::Widget,
        constraints: Rc<RefCell<LayoutConstraints>>,
        hook: impl Fn(i32, i32, i32, i32) + 'static,
    ) -> Self {
        Self::Leaf {
            widget,
            constraints,
            relayout_hook: Some(Rc::new(hook)),
        }
    }

    pub fn constraints(&self) -> &Rc<RefCell<LayoutConstraints>> {
        match self {
            Self::Leaf { constraints, .. } | Self::Container { constraints, .. } => constraints,
        }
    }

    pub fn fltk_widget(&self) -> fltk::widget::Widget {
        match self {
            Self::Leaf { widget, .. } => widget.clone(),
            Self::Container { node, .. } => node.fltk_widget(),
        }
    }

    pub fn set_native_visible(&self, visible: bool) {
        let mut w = self.fltk_widget();
        if !w.was_deleted() {
            if visible {
                w.show();
            } else {
                w.hide();
            }
        }
    }

    pub fn apply_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        match self {
            Self::Leaf {
                widget,
                relayout_hook,
                ..
            } => {
                let mut w_clone = widget.clone();
                if !w_clone.was_deleted() {
                    w_clone.resize(x, y, w, h);
                }
                if let Some(hook) = relayout_hook {
                    hook(x, y, w, h);
                }
            }
            Self::Container { node, .. } => {
                node.layout_in_rect(x, y, w, h);
            }
        }
    }
}

/// Active container entry on the thread-local context stack (`with Window(...)` / `with Flex(...)` / etc.).
#[derive(Clone)]
pub enum ContainerFrame {
    Window(Rc<RefCell<WindowNode>>),
    Generic(Rc<dyn ContainerNode>),
}

impl ContainerFrame {
    pub fn container_id(&self) -> u64 {
        match self {
            Self::Window(win) => win.borrow().container_id,
            Self::Generic(node) => node.container_id(),
        }
    }

    pub fn lifecycle(&self) -> Rc<WindowLifecycle> {
        match self {
            Self::Window(win) => Rc::clone(&win.borrow().lifecycle),
            Self::Generic(node) => node.lifecycle(),
        }
    }

    pub fn surface_is_card(&self) -> bool {
        match self {
            Self::Window(_) => false,
            Self::Generic(node) => node.surface_is_card(),
        }
    }

    pub fn inherited_text_align(&self) -> Option<text::TextAlign> {
        match self {
            Self::Window(_) => None,
            Self::Generic(node) => node.inherited_text_align(),
        }
    }

    pub fn as_tabs_controller(&self) -> Option<Rc<tabs::TabsController>> {
        match self {
            Self::Window(_) => None,
            Self::Generic(node) => node.as_tabs_controller(),
        }
    }

    pub fn as_accordion_controller(&self) -> Option<Rc<accordion::AccordionController>> {
        match self {
            Self::Window(_) => None,
            Self::Generic(node) => node.as_accordion_controller(),
        }
    }

    pub fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        match self {
            Self::Window(win) => WindowNode::add_child(win, child),
            Self::Generic(node) => node.add_child(child),
        }
    }

    pub fn request_relayout(&self) {
        match self {
            Self::Window(win) => WindowNode::relayout(win),
            Self::Generic(node) => node.request_relayout(),
        }
    }
}

pub fn set_constraints_visible(
    constraints: &Rc<RefCell<LayoutConstraints>>,
    fltk_widget: &fltk::widget::Widget,
    parent: &ContainerFrame,
    visible: bool,
) {
    constraints.borrow_mut().visible = visible;
    let mut w = fltk_widget.clone();
    if !w.was_deleted() {
        if visible {
            w.show();
        } else {
            w.hide();
        }
    }
    parent.request_relayout();
}

pub fn set_widget_tooltip(fltk_widget: &fltk::widget::Widget, text: &str) {
    let mut w = fltk_widget.clone();
    if !w.was_deleted() {
        w.set_tooltip(text);
    }
}

pub fn set_constraints_flex(
    constraints: &Rc<RefCell<LayoutConstraints>>,
    parent: &ContainerFrame,
    weight: f32,
) -> MfltkResult<()> {
    if !weight.is_finite() || weight < 0.0 {
        return Err(crate::error::MfltkError::Layout(format!(
            "flex weight must be finite and >= 0, got {weight}."
        )));
    }
    {
        let mut c = constraints.borrow_mut();
        c.flex_grow = weight;
        c.fill_main = weight > 0.0;
    }
    parent.request_relayout();
    Ok(())
}

pub fn set_constraints_col_span(
    constraints: &Rc<RefCell<LayoutConstraints>>,
    parent: &ContainerFrame,
    span: usize,
) -> MfltkResult<()> {
    if span == 0 {
        return Err(crate::error::MfltkError::Layout(
            "col_span must be >= 1.".to_string(),
        ));
    }
    constraints.borrow_mut().col_span = span;
    parent.request_relayout();
    Ok(())
}

pub fn set_constraints_min_width(
    constraints: &Rc<RefCell<LayoutConstraints>>,
    parent: &ContainerFrame,
    min_w: Option<i32>,
) -> MfltkResult<()> {
    if let Some(v) = min_w {
        if v <= 0 {
            return Err(crate::error::MfltkError::Layout(format!(
                "min_width must be > 0, got {v}."
            )));
        }
    }
    constraints.borrow_mut().min_width = min_w;
    parent.request_relayout();
    Ok(())
}

pub fn set_constraints_max_width(
    constraints: &Rc<RefCell<LayoutConstraints>>,
    parent: &ContainerFrame,
    max_w: Option<i32>,
) -> MfltkResult<()> {
    if let Some(v) = max_w {
        if v <= 0 {
            return Err(crate::error::MfltkError::Layout(format!(
                "max_width must be > 0, got {v}."
            )));
        }
    }
    constraints.borrow_mut().max_width = max_w;
    parent.request_relayout();
    Ok(())
}

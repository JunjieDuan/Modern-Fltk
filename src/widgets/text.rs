use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::theme::{ColorSpec, SemanticColor};
use crate::widgets::menu::ContextMenu;
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex,
    set_constraints_max_width, set_constraints_min_width, set_constraints_visible,
    set_widget_tooltip, ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::draw;
use fltk::enums::{Align, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontWeight {
    Normal,
    Medium,
    Bold,
}

impl FontWeight {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "normal" | "regular" => Ok(Self::Normal),
            "medium" | "semibold" => Ok(Self::Medium),
            "bold" => Ok(Self::Bold),
            other => Err(MfltkError::General(format!(
                "Invalid font weight '{other}': expected 'normal', 'medium', or 'bold'."
            ))),
        }
    }

    pub fn to_fltk_font(self) -> Font {
        self.to_fltk_font_with_mono(false)
    }

    pub fn to_fltk_font_with_mono(self, mono: bool) -> Font {
        if mono {
            match self {
                Self::Normal => Font::Courier,
                Self::Medium | Self::Bold => Font::CourierBold,
            }
        } else {
            match self {
                Self::Normal => Font::Helvetica,
                Self::Medium | Self::Bold => Font::HelveticaBold,
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

impl TextAlign {
    pub fn parse(raw: &str) -> MfltkResult<Self> {
        match raw.trim() {
            "left" | "start" => Ok(Self::Left),
            "center" => Ok(Self::Center),
            "right" | "end" => Ok(Self::Right),
            other => Err(MfltkError::Layout(format!(
                "Invalid text align '{other}': expected 'left', 'center', or 'right'."
            ))),
        }
    }

    pub fn to_fltk_align(self) -> Align {
        let horiz = match self {
            Self::Left => Align::Left,
            Self::Center => Align::Center,
            Self::Right => Align::Right,
        };
        horiz | Align::Inside | Align::Wrap
    }
}

struct TextState {
    content: String,
    font_size: i32,
    weight: FontWeight,
    mono: bool,
    color_spec: ColorSpec,
    text_align: Option<TextAlign>,
    parent_is_card: bool,
}

fn measure_text_intrinsic(
    content: &str,
    weight: FontWeight,
    mono: bool,
    font_size: i32,
) -> (i32, i32) {
    draw::set_font(weight.to_fltk_font_with_mono(mono), font_size);
    let (mw, mh) = draw::measure(content, false);
    let explicit_lines = content.split('\n').count().max(1) as i32;
    let longest_chars = content
        .split('\n')
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0) as i32;
    let fallback_char_w = (longest_chars * font_size * 58) / 100 + 8;
    let single_line_h = ((font_size * 135) / 100 + 4).max(18);
    let fallback_h = explicit_lines * (single_line_h - 3) + 4;
    let w = if mw > 0 { mw + 8 } else { fallback_char_w.max(16) };
    let h = if mh > 0 {
        mh.max(fallback_h)
    } else {
        fallback_h.max(single_line_h)
    };
    (w, h)
}

/// Semantic typography widget with chainable styling methods.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Text {
    widget_id: String,
    fltk_widget: fltk::widget::Widget,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<TextState>>,
    i18n_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl Text {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.fltk_widget.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "Text '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }

    fn sync_intrinsic_and_redraw(&self) {
        let (iw, ih) = {
            let st = self.state.borrow();
            measure_text_intrinsic(&st.content, st.weight, st.mono, st.font_size)
        };
        {
            let mut c = self.constraints.borrow_mut();
            c.intrinsic_width = iw;
            c.intrinsic_height = ih;
        }
        self.parent.request_relayout();
        request_widget_redraw(&self.fltk_widget);
    }
}

#[pymethods]
impl Text {
    #[new]
    #[pyo3(signature = (content, mono=false))]
    pub fn new(content: &str, mono: bool) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("text")?;
        let lifecycle = parent.lifecycle();
        let parent_is_card = parent.surface_is_card();

        let default_size = 14;
        let default_weight = FontWeight::Normal;
        let (iw, ih) = measure_text_intrinsic(content, default_weight, mono, default_size);

        let mut fltk_widget = fltk::widget::Widget::default().with_size(iw, ih);
        fltk_widget.set_frame(FrameType::NoBox);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let state = Rc::new(RefCell::new(TextState {
            content: content.to_string(),
            font_size: default_size,
            weight: default_weight,
            mono,
            color_spec: ColorSpec::Semantic(SemanticColor::Foreground),
            text_align: None,
            parent_is_card,
        }));

        let state_for_draw = Rc::clone(&state);
        let parent_for_draw = parent.clone();
        fltk_widget.draw(move |w| {
            let palette = runtime::current_theme_unchecked();
            let (content, font_size, weight, is_mono, color_spec, explicit_align, is_card) = {
                let st = state_for_draw.borrow();
                (
                    st.content.clone(),
                    st.font_size,
                    st.weight,
                    st.mono,
                    st.color_spec,
                    st.text_align,
                    st.parent_is_card,
                )
            };
            let bg = if is_card {
                palette.card
            } else {
                palette.background
            };
            primitives::clear_surface(w.x(), w.y(), w.w(), w.h(), bg);
            let fg = color_spec.resolve(&palette);
            let align = explicit_align
                .or_else(|| parent_for_draw.inherited_text_align())
                .unwrap_or(TextAlign::Left)
                .to_fltk_align();
            primitives::draw_label_text(
                &content,
                w.x(),
                w.y(),
                w.w(),
                w.h(),
                weight.to_fltk_font_with_mono(is_mono),
                font_size,
                fg,
                align,
            );
        });

        let mut c_init = LayoutConstraints::new(iw, ih, false, false);
        let state_for_hfw = Rc::clone(&state);
        c_init.height_for_width = Some(Rc::new(move |avail_w: i32| {
            let st = state_for_hfw.borrow();
            let (single_w, base_h) =
                measure_text_intrinsic(&st.content, st.weight, st.mono, st.font_size);
            if avail_w <= 0 || single_w <= avail_w {
                base_h
            } else {
                draw::set_font(st.weight.to_fltk_font_with_mono(st.mono), st.font_size);
                let wrap_w = (avail_w - 4).max(1);
                let (_, measured_wrap_h) = draw::wrap_measure(&st.content, wrap_w, false);
                let single_line_h = ((st.font_size * 135) / 100 + 4).max(18);
                let est_lines = (single_w + wrap_w - 1) / wrap_w;
                let fallback_wrap_h = (est_lines * (single_line_h - 4) + 6).max(base_h);
                if measured_wrap_h > 0 {
                    (measured_wrap_h + 4).max(fallback_wrap_h)
                } else {
                    fallback_wrap_h
                }
            }
        }));
        let constraints = Rc::new(RefCell::new(c_init));

        let state_for_refresh = Rc::clone(&state);
        let constraints_for_refresh = Rc::clone(&constraints);
        runtime::register_window_refresh_hook(lifecycle.window_id, move |_tokens| {
            let (new_iw, new_ih) = {
                let st = state_for_refresh.borrow();
                measure_text_intrinsic(&st.content, st.weight, st.mono, st.font_size)
            };
            let mut c = constraints_for_refresh.borrow_mut();
            c.intrinsic_width = new_iw;
            c.intrinsic_height = new_ih;
        })?;

        parent.add_child(ChildElement::leaf(
            fltk_widget.clone(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            widget_id,
            fltk_widget,
            lifecycle,
            parent,
            constraints,
            state,
            i18n_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    #[allow(clippy::self_named_constructors)]
    pub fn text<'py>(slf: Bound<'py, Self>, content: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_slot.borrow_mut() = None;
            this.state.borrow_mut().content = content.to_string();
            this.sync_intrinsic_and_redraw();
        }
        Ok(slf)
    }

    pub fn set_text<'py>(slf: Bound<'py, Self>, content: &str) -> PyResult<Bound<'py, Self>> {
        Self::text(slf, content)
    }

    #[pyo3(signature = (key, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let binding = crate::i18n::I18nBinding::new(key, crate::i18n::extract_i18n_kwargs(kwargs));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let st_rc = Rc::clone(&this.state);
            let c_rc = Rc::clone(&this.constraints);
            let p_clone = this.parent.clone();
            let w_clone = this.fltk_widget.clone();
            crate::i18n::bind_widget_i18n(
                this.lifecycle.window_id,
                &this.i18n_slot,
                &this.i18n_hook,
                binding,
                move |txt| {
                    let (iw, ih) = {
                        let mut st = st_rc.borrow_mut();
                        st.content = txt;
                        measure_text_intrinsic(&st.content, st.weight, st.mono, st.font_size)
                    };
                    {
                        let mut c = c_rc.borrow_mut();
                        c.intrinsic_width = iw;
                        c.intrinsic_height = ih;
                    }
                    p_clone.request_relayout();
                    request_widget_redraw(&w_clone);
                },
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn value(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.state.borrow().content.clone())
    }

    #[pyo3(signature = (enabled=true))]
    pub fn mono<'py>(slf: Bound<'py, Self>, enabled: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().mono = enabled;
            this.sync_intrinsic_and_redraw();
        }
        Ok(slf)
    }

    pub fn size<'py>(slf: Bound<'py, Self>, size: i32) -> PyResult<Bound<'py, Self>> {
        if !(6..=200).contains(&size) {
            return Err(MfltkError::General(format!(
                "Invalid Text font size {size}: expected logical pixel size between 6 and 200."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().font_size = size;
            this.sync_intrinsic_and_redraw();
        }
        Ok(slf)
    }

    pub fn weight<'py>(slf: Bound<'py, Self>, weight: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = FontWeight::parse(weight)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().weight = parsed;
            this.sync_intrinsic_and_redraw();
        }
        Ok(slf)
    }

    pub fn color<'py>(
        slf: Bound<'py, Self>,
        color: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        let spec = crate::widgets::button::extract_color_spec(color)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().color_spec = spec;
            let mut w = this.fltk_widget.clone();
            if !w.was_deleted() {
                w.redraw();
            }
        }
        Ok(slf)
    }

    pub fn muted<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().color_spec =
                ColorSpec::Semantic(SemanticColor::MutedForeground);
            let mut w = this.fltk_widget.clone();
            if !w.was_deleted() {
                w.redraw();
            }
        }
        Ok(slf)
    }

    pub fn align<'py>(slf: Bound<'py, Self>, align: &str) -> PyResult<Bound<'py, Self>> {
        let parsed = TextAlign::parse(align)?;
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.state.borrow_mut().text_align = Some(parsed);
            let mut w = this.fltk_widget.clone();
            if !w.was_deleted() {
                w.redraw();
            }
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(MfltkError::Layout(format!(
                "Text width must be > 0, got {width}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_width = Some(width);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn height<'py>(slf: Bound<'py, Self>, height: i32) -> PyResult<Bound<'py, Self>> {
        if height <= 0 {
            return Err(MfltkError::Layout(format!(
                "Text height must be > 0, got {height}."
            ))
            .into());
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().explicit_height = Some(height);
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_visible(&this.constraints, &this.fltk_widget, &this.parent, visible);
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.fltk_widget, text);
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_flex(&this.constraints, &this.parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_col_span(&this.constraints, &this.parent, span)?;
        }
        Ok(slf)
    }

    pub fn min_width<'py>(slf: Bound<'py, Self>, min_w: i32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_min_width(&this.constraints, &this.parent, Some(min_w))?;
        }
        Ok(slf)
    }

    pub fn max_width<'py>(slf: Bound<'py, Self>, max_w: i32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_constraints_max_width(&this.constraints, &this.parent, Some(max_w))?;
        }
        Ok(slf)
    }

    pub fn context_menu<'py>(
        slf: Bound<'py, Self>,
        menu: &ContextMenu,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            runtime::register_widget_context_menu(
                this.lifecycle.window_id,
                this.fltk_widget.clone(),
                menu.clone(),
            )?;
        }
        Ok(slf)
    }

    #[getter]
    pub fn is_visible(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self.constraints.borrow().visible)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let w = &self.fltk_widget;
        Ok((w.x(), w.y(), w.w(), w.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }

    fn __repr__(&self) -> String {
        format!("Text(id={:?})", self.widget_id)
    }
}

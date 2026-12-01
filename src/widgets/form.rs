use crate::drawing::primitives;
use crate::error::{MfltkError, MfltkResult};
use crate::runtime::{self, WindowLifecycle};
use crate::widgets::{
    request_widget_redraw, set_constraints_col_span, set_constraints_flex, set_constraints_visible,
    ChildElement, ContainerFrame, ContainerNode, LayoutConstraints,
};
use fltk::draw;
use fltk::enums::{Align, Damage, Font, FrameType};
use fltk::prelude::*;
use pyo3::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const LABEL_H: i32 = 20;
const FIELD_GAP: i32 = 5;

fn measure_footer_height(text: &str, avail_w: i32) -> i32 {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0;
    }
    draw::set_font(Font::Helvetica, 12);
    let wrap_w = (avail_w - 4).max(40);
    let (single_w, _) = draw::measure(trimmed, false);
    if single_w <= wrap_w {
        18
    } else {
        let (_, wh) = draw::wrap_measure(trimmed, wrap_w, false);
        let est_lines = ((single_w + wrap_w - 1) / wrap_w).max(1);
        let fallback = est_lines * 16 + 4;
        if wh > 0 {
            (wh + 4).max(18)
        } else {
            fallback.max(18)
        }
    }
}

pub struct FormFieldNode {
    pub container_id: u64,
    pub widget_id: String,
    pub label: String,
    pub description: String,
    pub error: Option<String>,
    pub required: bool,
    pub surface_is_card: bool,
    pub outer_group: fltk::group::Group,
    pub lifecycle: Rc<WindowLifecycle>,
    pub parent: ContainerFrame,
    pub self_constraints: Rc<RefCell<LayoutConstraints>>,
    pub children: Vec<ChildElement>,
    pub entered: bool,
}

impl FormFieldNode {
    fn active_footer_text(&self) -> Option<(&str, bool)> {
        if let Some(ref err) = self.error {
            if !err.trim().is_empty() {
                return Some((err.as_str(), true));
            }
        }
        if !self.description.trim().is_empty() {
            return Some((self.description.as_str(), false));
        }
        None
    }

    pub fn compute_height_for_width(this: &Rc<RefCell<Self>>, avail_w: i32) -> i32 {
        let b = this.borrow();
        let w = avail_w.max(64);
        let mut total = 0i32;
        if !b.label.trim().is_empty() {
            total += LABEL_H + FIELD_GAP;
        }
        let mut vis_count = 0usize;
        for ch in &b.children {
            let c = ch.constraints().borrow();
            if !c.visible {
                continue;
            }
            let cw = c.explicit_width.unwrap_or(w).min(w).max(1);
            total += c.effective_height_for_width(cw);
            vis_count += 1;
        }
        if vis_count > 1 {
            total += FIELD_GAP * ((vis_count as i32) - 1);
        }
        if let Some((ft, _)) = b.active_footer_text() {
            let fh = measure_footer_height(ft, w);
            if fh > 0 {
                total += FIELD_GAP + fh;
            }
        }
        total.max(24)
    }

    pub fn sync_intrinsic_and_children_invalid(this: &Rc<RefCell<Self>>) {
        let (has_err, hooks) = {
            let b = this.borrow();
            let err_flag = b.error.as_ref().is_some_and(|s| !s.trim().is_empty());
            let hs: Vec<_> = b
                .children
                .iter()
                .filter_map(|ch| ch.constraints().borrow().set_invalid_hook.clone())
                .collect();
            (err_flag, hs)
        };
        for h in hooks {
            h(has_err);
        }

        let ih = Self::compute_height_for_width(this, 260);
        let mut max_w = 200i32;
        {
            let b = this.borrow();
            for ch in &b.children {
                let c = ch.constraints().borrow();
                if c.visible {
                    max_w = max_w.max(c.effective_width());
                }
            }
            let mut sc = b.self_constraints.borrow_mut();
            sc.intrinsic_width = max_w;
            sc.intrinsic_height = ih;
        }
    }

    pub fn layout_in_rect(this: &Rc<RefCell<Self>>, x: i32, y: i32, w: i32, h: i32) {
        let (has_label, mut outer_grp, children, closed) = {
            let b = this.borrow();
            (
                !b.label.trim().is_empty(),
                b.outer_group.clone(),
                b.children.clone(),
                b.lifecycle.is_closed() || b.outer_group.was_deleted(),
            )
        };
        if closed || w <= 0 || h <= 0 {
            return;
        }

        outer_grp.resize(x, y, w, h);
        let mut cy = y;
        if has_label {
            cy += LABEL_H + FIELD_GAP;
        }

        for ch in &children {
            let vis = ch.constraints().borrow().visible;
            ch.set_native_visible(vis);
            if !vis {
                continue;
            }
            let (cw, ch_h) = {
                let c = ch.constraints().borrow();
                let tw = if let Some(ew) = c.explicit_width {
                    c.clamp_width(ew)
                } else if c.stretch_cross_by_default || c.fill_main {
                    c.clamp_width(w)
                } else {
                    c.effective_width().min(w)
                };
                (tw, c.effective_height_for_width(tw))
            };
            ch.apply_rect(x, cy, cw, ch_h);
            cy += ch_h + FIELD_GAP;
        }
        outer_grp.init_sizes();
        outer_grp.redraw();
    }
}

struct FormFieldContainerHandle(Rc<RefCell<FormFieldNode>>);

impl ContainerNode for FormFieldContainerHandle {
    fn container_id(&self) -> u64 {
        self.0.borrow().container_id
    }

    fn lifecycle(&self) -> Rc<WindowLifecycle> {
        Rc::clone(&self.0.borrow().lifecycle)
    }

    fn surface_is_card(&self) -> bool {
        self.0.borrow().surface_is_card
    }

    fn fltk_widget(&self) -> fltk::widget::Widget {
        self.0.borrow().outer_group.as_base_widget()
    }

    fn layout_in_rect(&self, x: i32, y: i32, w: i32, h: i32) {
        FormFieldNode::layout_in_rect(&self.0, x, y, w, h);
    }

    fn add_child(&self, child: ChildElement) -> MfltkResult<()> {
        let mut grp = {
            let mut b = self.0.borrow_mut();
            if b.lifecycle.is_closed() || b.outer_group.was_deleted() {
                return Err(MfltkError::Lifecycle(
                    "Cannot add child widget to a destroyed FormField.".to_string(),
                ));
            }
            b.children.push(child.clone());
            b.outer_group.clone()
        };
        let fw = child.fltk_widget();
        grp.add(&fw);
        fltk::group::Group::set_current(None::<&fltk::group::Group>);
        FormFieldNode::sync_intrinsic_and_children_invalid(&self.0);
        Ok(())
    }

    fn request_relayout(&self) {
        FormFieldNode::sync_intrinsic_and_children_invalid(&self.0);
        let (parent, closed) = {
            let b = self.0.borrow();
            (
                b.parent.clone(),
                b.lifecycle.is_closed() || b.outer_group.was_deleted(),
            )
        };
        if !closed {
            parent.request_relayout();
        }
    }
}

/// Declarative form field wrapper combining a bold label (+ optional required `*`),
/// input control slot, and dynamic description / danger error message with automatic relayout.
#[pyclass(module = "modernfltk", unsendable)]
pub struct FormField {
    node: Rc<RefCell<FormFieldNode>>,
    i18n_label_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_desc_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_err_slot: Rc<RefCell<Option<crate::i18n::I18nBinding>>>,
    i18n_hook: Cell<bool>,
}

impl FormField {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        let b = self.node.borrow();
        if b.lifecycle.is_closed() || b.outer_group.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "FormField '{}' belongs to a closed window or has been destroyed.",
                b.widget_id
            )));
        }
        Ok(())
    }

    fn ensure_locale_hook_registered(&self) -> MfltkResult<()> {
        if self.i18n_hook.replace(true) {
            return Ok(());
        }
        let win_id = self.node.borrow().lifecycle.window_id;
        let l_slot = Rc::clone(&self.i18n_label_slot);
        let d_slot = Rc::clone(&self.i18n_desc_slot);
        let e_slot = Rc::clone(&self.i18n_err_slot);
        let weak_node = Rc::downgrade(&self.node);
        runtime::register_window_locale_hook(win_id, move |_loc| {
            let Some(strong) = weak_node.upgrade() else {
                return;
            };
            let nl = l_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
            let nd = d_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
            let ne = e_slot.borrow().as_ref().map(crate::i18n::I18nBinding::resolve);
            let (parent, outer_w) = {
                let Ok(mut b) = strong.try_borrow_mut() else {
                    return;
                };
                if let Some(l) = nl {
                    b.label = l;
                }
                if let Some(d) = nd {
                    b.description = d;
                }
                if let Some(e) = ne {
                    b.error = Some(e);
                }
                (b.parent.clone(), b.outer_group.as_base_widget())
            };
            FormFieldNode::sync_intrinsic_and_children_invalid(&strong);
            parent.request_relayout();
            request_widget_redraw(&outer_w);
        })
    }
}

#[pymethods]
impl FormField {
    #[new]
    #[pyo3(signature = (label="", description="", error=None, required=false))]
    pub fn new(
        label: &str,
        description: &str,
        error: Option<&str>,
        required: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (container_id, widget_id) = runtime::next_entity_id("form-field")?;
        let lifecycle = parent.lifecycle();
        let surface_is_card = parent.surface_is_card();

        let mut outer_group = fltk::group::Group::new(0, 0, 260, 64, None);
        outer_group.set_frame(FrameType::NoBox);
        outer_group.super_draw(false);
        outer_group.make_resizable(false);
        outer_group.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        let self_constraints = Rc::new(RefCell::new(LayoutConstraints::new(220, 64, false, true)));
        let node = Rc::new(RefCell::new(FormFieldNode {
            container_id,
            widget_id,
            label: label.to_string(),
            description: description.to_string(),
            error: error.filter(|s| !s.trim().is_empty()).map(str::to_string),
            required,
            surface_is_card,
            outer_group: outer_group.clone(),
            lifecycle: Rc::clone(&lifecycle),
            parent: parent.clone(),
            self_constraints: Rc::clone(&self_constraints),
            children: Vec::new(),
            entered: false,
        }));

        let weak_hfw = Rc::downgrade(&node);
        self_constraints.borrow_mut().height_for_width = Some(Rc::new(move |avail_w: i32| {
            if let Some(strong) = weak_hfw.upgrade() {
                FormFieldNode::compute_height_for_width(&strong, avail_w)
            } else {
                36
            }
        }));

        let weak_draw = Rc::downgrade(&node);
        outer_group.draw(move |grp| {
            let full_redraw = grp.damage_type() != Damage::Child;
            if full_redraw {
                if let Some(strong) = weak_draw.upgrade() {
                    let pal = runtime::current_theme_unchecked();
                    let (lbl, req, footer_info, is_card, children_h) = {
                        let b = strong.borrow();
                        let ft = b
                            .active_footer_text()
                            .map(|(s, is_err)| (s.to_string(), is_err));
                        let mut ch_sum = 0i32;
                        let mut vis_cnt = 0usize;
                        for ch in &b.children {
                            let c = ch.constraints().borrow();
                            if c.visible {
                                let cw = c.explicit_width.unwrap_or(grp.w()).min(grp.w()).max(1);
                                ch_sum += c.effective_height_for_width(cw);
                                vis_cnt += 1;
                            }
                        }
                        if vis_cnt > 1 {
                            ch_sum += FIELD_GAP * ((vis_cnt as i32) - 1);
                        }
                        (b.label.clone(), b.required, ft, b.surface_is_card, ch_sum)
                    };

                    let bg = if is_card { pal.card } else { pal.background };
                    primitives::clear_surface(grp.x(), grp.y(), grp.w(), grp.h(), bg);

                    let mut cur_y = grp.y();
                    if !lbl.trim().is_empty() {
                        draw::set_font(Font::HelveticaBold, 13);
                        let (lw, _) = draw::measure(&lbl, false);
                        let draw_lw = lw.max(8).min((grp.w() - 16).max(8));
                        primitives::draw_label_text(
                            &lbl,
                            grp.x(),
                            cur_y,
                            draw_lw + 4,
                            LABEL_H,
                            Font::HelveticaBold,
                            13,
                            pal.foreground,
                            Align::Left | Align::Inside | Align::Clip,
                        );
                        if req {
                            primitives::draw_label_text(
                                "*",
                                grp.x() + draw_lw + 4,
                                cur_y,
                                14,
                                LABEL_H,
                                Font::HelveticaBold,
                                13,
                                pal.danger,
                                Align::Left | Align::Inside,
                            );
                        }
                        cur_y += LABEL_H + FIELD_GAP;
                    }
                    cur_y += children_h;

                    if let Some((ft_txt, is_err)) = footer_info {
                        let fy = cur_y + FIELD_GAP;
                        let fh = (grp.y() + grp.h() - fy).max(16);
                        primitives::draw_label_text(
                            &ft_txt,
                            grp.x(),
                            fy,
                            grp.w().max(16),
                            fh,
                            Font::Helvetica,
                            12,
                            if is_err {
                                pal.danger
                            } else {
                                pal.muted_foreground
                            },
                            Align::TopLeft | Align::Inside | Align::Wrap,
                        );
                    }
                }
            }
            grp.draw_children();
        });

        let handle: Rc<dyn ContainerNode> = Rc::new(FormFieldContainerHandle(Rc::clone(&node)));
        parent.add_child(ChildElement::Container {
            node: handle,
            constraints: self_constraints,
        })?;

        Ok(Self {
            node,
            i18n_label_slot: Rc::new(RefCell::new(None)),
            i18n_desc_slot: Rc::new(RefCell::new(None)),
            i18n_err_slot: Rc::new(RefCell::new(None)),
            i18n_hook: Cell::new(false),
        })
    }

    fn __enter__<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut b = this.node.borrow_mut();
            if b.entered {
                return Err(MfltkError::Layout(
                    "FormField context has already been entered and cannot be entered again."
                        .to_string(),
                )
                .into());
            }
            b.entered = true;
        }
        let handle: Rc<dyn ContainerNode> =
            Rc::new(FormFieldContainerHandle(Rc::clone(&slf.borrow().node)));
        runtime::push_container(ContainerFrame::Generic(handle))?;
        Ok(slf)
    }

    #[pyo3(signature = (exc_type=None, _exc_value=None, _traceback=None))]
    fn __exit__(
        &self,
        exc_type: Option<&Bound<'_, PyAny>>,
        _exc_value: Option<&Bound<'_, PyAny>>,
        _traceback: Option<&Bound<'_, PyAny>>,
    ) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let cid = {
            let mut b = self.node.borrow_mut();
            b.entered = false;
            b.container_id
        };
        runtime::pop_expected_container(cid)?;
        if exc_type.is_none() {
            FormFieldNode::sync_intrinsic_and_children_invalid(&self.node);
            let parent = self.node.borrow().parent.clone();
            parent.request_relayout();
        }
        Ok(false)
    }

    pub fn set_label<'py>(slf: Bound<'py, Self>, label: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_label_slot.borrow_mut() = None;
            let (parent, w) = {
                let mut b = this.node.borrow_mut();
                b.label = label.to_string();
                (b.parent.clone(), b.outer_group.as_base_widget())
            };
            FormFieldNode::sync_intrinsic_and_children_invalid(&this.node);
            parent.request_relayout();
            request_widget_redraw(&w);
        }
        Ok(slf)
    }

    pub fn set_description<'py>(
        slf: Bound<'py, Self>,
        description: &str,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_desc_slot.borrow_mut() = None;
            let (parent, w) = {
                let mut b = this.node.borrow_mut();
                b.description = description.to_string();
                (b.parent.clone(), b.outer_group.as_base_widget())
            };
            FormFieldNode::sync_intrinsic_and_children_invalid(&this.node);
            parent.request_relayout();
            request_widget_redraw(&w);
        }
        Ok(slf)
    }

    #[pyo3(signature = (error=None))]
    pub fn set_error<'py>(
        slf: Bound<'py, Self>,
        error: Option<&str>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            *this.i18n_err_slot.borrow_mut() = None;
            let (parent, w) = {
                let mut b = this.node.borrow_mut();
                b.error = error.filter(|s| !s.trim().is_empty()).map(str::to_string);
                (b.parent.clone(), b.outer_group.as_base_widget())
            };
            FormFieldNode::sync_intrinsic_and_children_invalid(&this.node);
            parent.request_relayout();
            request_widget_redraw(&w);
        }
        Ok(slf)
    }

    pub fn clear_error<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        Self::set_error(slf, None)
    }

    #[pyo3(signature = (label_key, desc_key=None, **kwargs))]
    pub fn i18n<'py>(
        slf: Bound<'py, Self>,
        label_key: &str,
        desc_key: Option<&str>,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let l_bind = crate::i18n::I18nBinding::new(label_key, params.clone());
        let d_bind = desc_key.map(|dk| crate::i18n::I18nBinding::new(dk, params));
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_l = l_bind.resolve();
            let init_d = d_bind.as_ref().map(crate::i18n::I18nBinding::resolve);
            *this.i18n_label_slot.borrow_mut() = Some(l_bind);
            *this.i18n_desc_slot.borrow_mut() = d_bind;
            let (parent, w) = {
                let mut b = this.node.borrow_mut();
                b.label = init_l;
                if let Some(d) = init_d {
                    b.description = d;
                }
                (b.parent.clone(), b.outer_group.as_base_widget())
            };
            this.ensure_locale_hook_registered()?;
            FormFieldNode::sync_intrinsic_and_children_invalid(&this.node);
            parent.request_relayout();
            request_widget_redraw(&w);
        }
        Ok(slf)
    }

    #[pyo3(signature = (error_key, **kwargs))]
    pub fn i18n_error<'py>(
        slf: Bound<'py, Self>,
        error_key: &str,
        kwargs: Option<&Bound<'py, pyo3::types::PyDict>>,
    ) -> PyResult<Bound<'py, Self>> {
        let params = crate::i18n::extract_i18n_kwargs(kwargs);
        let e_bind = crate::i18n::I18nBinding::new(error_key, params);
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let init_e = e_bind.resolve();
            *this.i18n_err_slot.borrow_mut() = Some(e_bind);
            let (parent, w) = {
                let mut b = this.node.borrow_mut();
                b.error = Some(init_e);
                (b.parent.clone(), b.outer_group.as_base_widget())
            };
            this.ensure_locale_hook_registered()?;
            FormFieldNode::sync_intrinsic_and_children_invalid(&this.node);
            parent.request_relayout();
            request_widget_redraw(&w);
        }
        Ok(slf)
    }

    #[getter]
    pub fn error(&self) -> PyResult<Option<String>> {
        self.ensure_alive()?;
        Ok(self.node.borrow().error.clone())
    }

    #[getter]
    pub fn has_error(&self) -> PyResult<bool> {
        self.ensure_alive()?;
        Ok(self
            .node
            .borrow()
            .error
            .as_ref()
            .is_some_and(|s| !s.trim().is_empty()))
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("FormField width must be > 0, got {width}.")).into(),
            );
        }
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            sc.borrow_mut().explicit_width = Some(width);
            parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn flex<'py>(slf: Bound<'py, Self>, weight: f32) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            set_constraints_flex(&sc, &parent, weight)?;
        }
        Ok(slf)
    }

    pub fn col_span<'py>(slf: Bound<'py, Self>, span: usize) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, parent) = {
                let b = this.node.borrow();
                (Rc::clone(&b.self_constraints), b.parent.clone())
            };
            set_constraints_col_span(&sc, &parent, span)?;
        }
        Ok(slf)
    }

    #[pyo3(signature = (visible=true))]
    pub fn visible<'py>(slf: Bound<'py, Self>, visible: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let (sc, w, parent) = {
                let b = this.node.borrow();
                (
                    Rc::clone(&b.self_constraints),
                    b.outer_group.as_base_widget(),
                    b.parent.clone(),
                )
            };
            set_constraints_visible(&sc, &w, &parent, visible);
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let g = &self.node.borrow().outer_group;
        Ok((g.x(), g.y(), g.w(), g.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.node.borrow().widget_id.clone())
    }
}

struct FormBindingEntry {
    key: String,
    widget: Py<PyAny>,
    field: Option<Py<FormField>>,
    initial_value: Py<PyAny>,
    required: bool,
    required_message: Option<String>,
    validator: Option<Py<PyAny>>,
}

struct FormInner {
    entries: Vec<FormBindingEntry>,
    errors: Vec<(String, String)>,
    on_submit: Option<Py<PyAny>>,
}

fn read_bound_widget_value<'py>(py: Python<'py>, widget: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    if widget.hasattr("checked")? {
        return widget.getattr("checked");
    }
    if widget.hasattr("tags")? {
        return widget.getattr("tags");
    }
    if widget.hasattr("value")? {
        return widget.getattr("value");
    }
    let _ = py;
    Err(MfltkError::General(
        "Bound widget in Form must expose '.value', '.checked', or '.tags'.".to_string(),
    )
    .into())
}

fn write_bound_widget_value<'py>(
    widget: &Bound<'py, PyAny>,
    val: &Bound<'py, PyAny>,
) -> PyResult<()> {
    if widget.hasattr("set_checked")? {
        widget.call_method1("set_checked", (val,))?;
        return Ok(());
    }
    if widget.hasattr("set_tags")? {
        widget.call_method1("set_tags", (val,))?;
        return Ok(());
    }
    let type_name = widget.get_type().name()?.to_string();
    if type_name == "RangeSlider" {
        let seq = val.downcast::<pyo3::types::PySequence>().map_err(|_| {
            MfltkError::General("RangeSlider value in Form.set_values must be a (low, high) sequence.".to_string())
        })?;
        if seq.len()? != 2 {
            return Err(MfltkError::General(
                "RangeSlider value in Form.set_values must have exactly 2 elements.".to_string(),
            )
            .into());
        }
        widget.call_method1("set_value", (seq.get_item(0)?, seq.get_item(1)?))?;
        return Ok(());
    }
    if widget.hasattr("set_value")? {
        widget.call_method1("set_value", (val,))?;
        return Ok(());
    }
    Err(MfltkError::General(format!(
        "Widget of type '{type_name}' does not support Form.set_values / reset."
    ))
    .into())
}

fn is_value_empty_for_required(widget: &Bound<'_, PyAny>, val: &Bound<'_, PyAny>) -> PyResult<bool> {
    if val.is_none() {
        return Ok(true);
    }
    if widget.hasattr("checked")? {
        if let Ok(flag) = val.extract::<bool>() {
            return Ok(!flag);
        }
    }
    if let Ok(s) = val.extract::<String>() {
        return Ok(s.trim().is_empty());
    }
    if let Ok(seq) = val.downcast::<pyo3::types::PySequence>() {
        return Ok(seq.len()? == 0);
    }
    Ok(false)
}

fn apply_entry_error_visual(
    py: Python<'_>,
    entry: &FormBindingEntry,
    err_msg: Option<&str>,
) -> PyResult<()> {
    if let Some(ref ff_py) = entry.field {
        let ff = ff_py.bind(py);
        match err_msg {
            Some(msg) => {
                ff.call_method1("set_error", (msg,))?;
            }
            None => {
                ff.call_method0("clear_error")?;
            }
        }
    } else {
        let w = entry.widget.bind(py);
        if w.hasattr("invalid")? {
            w.call_method1("invalid", (err_msg.is_some(),))?;
        }
    }
    Ok(())
}

/// Aggregate multi-field Form controller coordinating batch dictionary extraction (`values`),
/// batch population (`set_values`), initial-snapshot `reset()`, and declarative validation rules
/// automatically synced with `FormField` error banners and widget `.invalid()` borders.
#[pyclass(module = "modernfltk", unsendable)]
pub struct Form {
    inner: Rc<RefCell<FormInner>>,
}

#[pymethods]
impl Form {
    #[new]
    pub fn new() -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        Ok(Self {
            inner: Rc::new(RefCell::new(FormInner {
                entries: Vec::new(),
                errors: Vec::new(),
                on_submit: None,
            })),
        })
    }

    #[pyo3(signature = (key, widget, field=None, required=false, required_message=None, validator=None))]
    #[allow(clippy::too_many_arguments)]
    pub fn bind<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        key: &str,
        widget: &Bound<'py, PyAny>,
        field: Option<Bound<'py, FormField>>,
        required: bool,
        required_message: Option<String>,
        validator: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        let trimmed = key.trim();
        if trimmed.is_empty() {
            return Err(MfltkError::General("Form.bind key cannot be empty.".to_string()).into());
        }
        if let Some(ref v_fn) = validator {
            if !v_fn.is_callable() {
                return Err(MfltkError::Callback(format!(
                    "Form.bind validator for '{trimmed}' must be callable."
                ))
                .into());
            }
        }
        let init_val = read_bound_widget_value(py, widget)?.unbind();
        let new_entry = FormBindingEntry {
            key: trimmed.to_string(),
            widget: widget.clone().unbind(),
            field: field.map(Bound::unbind),
            initial_value: init_val,
            required,
            required_message,
            validator: validator.map(Bound::unbind),
        };
        {
            let this = slf.borrow();
            let mut st = this.inner.borrow_mut();
            if let Some(existing) = st.entries.iter_mut().find(|e| e.key == trimmed) {
                *existing = new_entry;
            } else {
                st.entries.push(new_entry);
            }
        }
        Ok(slf)
    }

    pub fn unbind<'py>(slf: Bound<'py, Self>, key: &str) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        let trimmed = key.trim();
        {
            let this = slf.borrow();
            let mut st = this.inner.borrow_mut();
            st.entries.retain(|e| e.key != trimmed);
            st.errors.retain(|(k, _)| k != trimmed);
        }
        Ok(slf)
    }

    pub fn get_values<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, pyo3::types::PyDict>> {
        runtime::ensure_gui_thread()?;
        let dict = pyo3::types::PyDict::new(py);
        let st = self.inner.borrow();
        for entry in &st.entries {
            let val = read_bound_widget_value(py, entry.widget.bind(py))?;
            dict.set_item(&entry.key, val)?;
        }
        Ok(dict)
    }

    #[getter(values)]
    pub fn prop_values<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, pyo3::types::PyDict>> {
        self.get_values(py)
    }

    #[pyo3(signature = (key, default=None))]
    pub fn get<'py>(
        &self,
        py: Python<'py>,
        key: &str,
        default: Option<Bound<'py, PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        runtime::ensure_gui_thread()?;
        let trimmed = key.trim();
        let st = self.inner.borrow();
        if let Some(entry) = st.entries.iter().find(|e| e.key == trimmed) {
            return read_bound_widget_value(py, entry.widget.bind(py));
        }
        Ok(default.unwrap_or_else(|| py.None().into_bound(py)))
    }

    #[pyo3(signature = (values, clear_errors=true))]
    pub fn set_values<'py>(
        slf: Bound<'py, Self>,
        py: Python<'py>,
        values: &Bound<'py, PyAny>,
        clear_errors: bool,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        let mapping = values.downcast::<pyo3::types::PyMapping>().map_err(|_| {
            MfltkError::General("Form.set_values expects a dict or mapping.".to_string())
        })?;
        {
            let this = slf.borrow();
            let mut st = this.inner.borrow_mut();
            for entry in &st.entries {
                if let Ok(v) = mapping.get_item(&entry.key) {
                    write_bound_widget_value(entry.widget.bind(py), &v)?;
                    if clear_errors {
                        apply_entry_error_visual(py, entry, None)?;
                    }
                }
            }
            if clear_errors {
                st.errors.clear();
            }
        }
        Ok(slf)
    }

    pub fn validate(&self, py: Python<'_>) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        let mut next_errors: Vec<(String, String)> = Vec::new();
        let entries_len = self.inner.borrow().entries.len();

        for idx in 0..entries_len {
            let (key, widget_py, field_py, required, req_msg, val_fn) = {
                let st = self.inner.borrow();
                let e = &st.entries[idx];
                (
                    e.key.clone(),
                    e.widget.clone_ref(py),
                    e.field.as_ref().map(|f| f.clone_ref(py)),
                    e.required,
                    e.required_message.clone(),
                    e.validator.as_ref().map(|v| v.clone_ref(py)),
                )
            };

            let w_bound = widget_py.bind(py);
            let cur_val = read_bound_widget_value(py, w_bound)?;
            let mut err_opt: Option<String> = None;

            if required && is_value_empty_for_required(w_bound, &cur_val)? {
                err_opt = Some(req_msg.unwrap_or_else(|| {
                    crate::i18n::translate_key("@mfltk.form.required")
                }));
            } else if let Some(v_py) = val_fn {
                let res = v_py.bind(py).call1((&cur_val,))?;
                if !res.is_none() {
                    if let Ok(flag) = res.extract::<bool>() {
                        if !flag {
                            err_opt = Some(crate::i18n::translate_key("@mfltk.form.invalid"));
                        }
                    } else if let Ok(msg) = res.extract::<String>() {
                        if !msg.trim().is_empty() {
                            err_opt = Some(msg);
                        }
                    }
                }
            }

            let temp_entry = FormBindingEntry {
                key: key.clone(),
                widget: widget_py,
                field: field_py,
                initial_value: py.None(),
                required,
                required_message: None,
                validator: None,
            };
            apply_entry_error_visual(py, &temp_entry, err_opt.as_deref())?;
            if let Some(msg) = err_opt {
                next_errors.push((key, msg));
            }
        }

        let is_ok = next_errors.is_empty();
        self.inner.borrow_mut().errors = next_errors;
        Ok(is_ok)
    }

    pub fn clear_errors<'py>(slf: Bound<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        {
            let this = slf.borrow();
            let mut st = this.inner.borrow_mut();
            for entry in &st.entries {
                apply_entry_error_visual(py, entry, None)?;
            }
            st.errors.clear();
        }
        Ok(slf)
    }

    pub fn reset<'py>(slf: Bound<'py, Self>, py: Python<'py>) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        {
            let this = slf.borrow();
            let mut st = this.inner.borrow_mut();
            for entry in &st.entries {
                write_bound_widget_value(entry.widget.bind(py), entry.initial_value.bind(py))?;
                apply_entry_error_visual(py, entry, None)?;
            }
            st.errors.clear();
        }
        Ok(slf)
    }

    pub fn on_submit<'py>(
        slf: Bound<'py, Self>,
        callback: Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        runtime::ensure_gui_thread()?;
        if !callback.is_callable() {
            return Err(MfltkError::Callback(
                "Form.on_submit argument must be callable.".to_string(),
            )
            .into());
        }
        slf.borrow().inner.borrow_mut().on_submit = Some(callback.unbind());
        Ok(slf)
    }

    pub fn submit(&self, py: Python<'_>) -> PyResult<bool> {
        if !self.validate(py)? {
            return Ok(false);
        }
        let cb_opt = self
            .inner
            .borrow()
            .on_submit
            .as_ref()
            .map(|cb| cb.clone_ref(py));
        if let Some(cb) = cb_opt {
            let vals = self.get_values(py)?;
            cb.bind(py).call1((vals,))?;
        }
        Ok(true)
    }

    #[getter]
    pub fn errors<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, pyo3::types::PyDict>> {
        runtime::ensure_gui_thread()?;
        let dict = pyo3::types::PyDict::new(py);
        for (k, v) in &self.inner.borrow().errors {
            dict.set_item(k, v)?;
        }
        Ok(dict)
    }

    #[getter]
    pub fn is_valid(&self) -> PyResult<bool> {
        runtime::ensure_gui_thread()?;
        Ok(self.inner.borrow().errors.is_empty())
    }

    #[getter]
    pub fn keys(&self) -> PyResult<Vec<String>> {
        runtime::ensure_gui_thread()?;
        Ok(self
            .inner
            .borrow()
            .entries
            .iter()
            .map(|e| e.key.clone())
            .collect())
    }
}

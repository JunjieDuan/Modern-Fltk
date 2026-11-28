use crate::error::{MfltkError, MfltkResult};
use crate::event::Event;
use crate::runtime::{self, WindowLifecycle};
use crate::theme::ThemeTokens;
use crate::widgets::{
    set_constraints_col_span, set_constraints_flex, set_constraints_visible, set_widget_tooltip,
    ChildElement, ContainerFrame, LayoutConstraints,
};
use fltk::enums::{Font, FrameType};
use fltk::prelude::*;
use fltk::tree::{Tree, TreeConnectorStyle, TreeItem, TreeReason, TreeSelect};
use pyo3::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

fn style_tree(tree: &mut Tree, palette: &ThemeTokens) {
    tree.set_frame(FrameType::FlatBox);
    tree.set_color(palette.card.to_fltk());
    tree.set_scrollbar_size(10);
    tree.set_item_label_fgcolor(palette.foreground.to_fltk());
    tree.set_item_label_bgcolor(palette.card.to_fltk());
    tree.set_selection_color(palette.text_selection_bg().blend(palette.secondary, 34).to_fltk());
    tree.set_connector_color(palette.border.to_fltk());
    tree.set_connector_style(TreeConnectorStyle::Solid);
    tree.set_item_label_font(Font::Helvetica);
    tree.set_item_label_size(14);
    tree.set_margin_left(10);
    tree.set_margin_top(8);
    tree.set_line_spacing(4);

    // Re-color all already-created TreeItems so dynamic dark<->light theme switches never leave black bars!
    if let Some(items) = tree.get_items() {
        for mut item in items {
            item.set_label_fgcolor(palette.foreground.to_fltk());
            item.set_label_bgcolor(palette.card.to_fltk());
        }
    }
}

fn item_full_path(tree: &Tree, item: &TreeItem) -> String {
    tree.item_pathname(item).unwrap_or_default()
}

struct TreeViewState {
    widget_id: String,
    on_select: Option<Py<PyAny>>,
}

/// Hierarchical TreeView widget styled via Design Tokens for file browsers and outlines.
#[pyclass(module = "modernfltk", unsendable)]
pub struct TreeView {
    widget_id: String,
    tree: Tree,
    lifecycle: Rc<WindowLifecycle>,
    parent: ContainerFrame,
    constraints: Rc<RefCell<LayoutConstraints>>,
    state: Rc<RefCell<TreeViewState>>,
}

impl TreeView {
    fn ensure_alive(&self) -> MfltkResult<()> {
        runtime::ensure_gui_thread()?;
        if self.lifecycle.is_closed() || self.tree.was_deleted() {
            return Err(MfltkError::Lifecycle(format!(
                "TreeView '{}' belongs to a closed window or has been destroyed.",
                self.widget_id
            )));
        }
        Ok(())
    }
}

#[pymethods]
impl TreeView {
    #[new]
    #[pyo3(signature = (items=None, show_root=false, multi_select=false))]
    pub fn new(
        items: Option<Vec<String>>,
        show_root: bool,
        multi_select: bool,
    ) -> PyResult<Self> {
        runtime::ensure_gui_thread()?;
        let parent = runtime::current_container()?;
        let (_id, widget_id) = runtime::next_entity_id("tree-view")?;
        let lifecycle = parent.lifecycle();
        let palette = runtime::current_theme()?;

        let iw = 240;
        let ih = 220;
        let mut tree = Tree::default().with_size(iw, ih);
        tree.set_show_root(show_root);
        tree.set_select_mode(if multi_select {
            TreeSelect::Multi
        } else {
            TreeSelect::Single
        });
        style_tree(&mut tree, &palette);
        tree.end();
        fltk::group::Group::set_current(None::<&fltk::group::Group>);

        tree.draw(|t| {
            let pal = runtime::current_theme_unchecked();
            if let Some(grp) = fltk::group::Group::from_dyn_widget(t) {
                if let Some(ch0) = grp.child(0) {
                    if let Some(vbar) = fltk::valuator::Scrollbar::from_dyn_widget(&ch0) {
                        crate::drawing::primitives::paint_capsule_scrollbar(
                            &vbar,
                            false,
                            pal.card,
                            pal.border,
                            pal.muted_foreground,
                        );
                    }
                }
                if let Some(ch1) = grp.child(1) {
                    if let Some(hbar) = fltk::valuator::Scrollbar::from_dyn_widget(&ch1) {
                        crate::drawing::primitives::paint_capsule_scrollbar(
                            &hbar,
                            true,
                            pal.card,
                            pal.border,
                            pal.muted_foreground,
                        );
                    }
                }
            }
        });

        if let Some(paths) = items {
            for p in paths {
                let _ = tree.add(&p);
            }
        }

        let state = Rc::new(RefCell::new(TreeViewState {
            widget_id: widget_id.clone(),
            on_select: None,
        }));

        let state_for_cb = Rc::clone(&state);
        tree.set_callback(move |t| {
            if t.callback_reason() == TreeReason::Selected {
                if let Some(item) = t.callback_item() {
                    let path = item_full_path(t, &item);
                    let clean_path = path.strip_prefix("ROOT/").unwrap_or(&path).to_string();
                    let extracted = Python::with_gil(|py| {
                        let st = state_for_cb.borrow();
                        st.on_select
                            .as_ref()
                            .map(|cb| (cb.clone_ref(py), st.widget_id.clone()))
                    });
                    if let Some((cb, wid)) = extracted {
                        let ev = Event::new(wid, "select", None, None).with_text(clean_path);
                        runtime::dispatch_event(&cb, ev);
                    }
                }
            }
        });

        let mut tree_for_theme = tree.clone();
        runtime::register_window_refresh_hook(lifecycle.window_id, move |tokens| {
            if !tree_for_theme.was_deleted() {
                style_tree(&mut tree_for_theme, tokens);
                tree_for_theme.redraw();
            }
        })?;

        let state_for_cleanup = Rc::clone(&state);
        runtime::register_window_cleanup_hook(lifecycle.window_id, move || {
            if let Ok(mut st) = state_for_cleanup.try_borrow_mut() {
                st.on_select = None;
            }
        })?;

        let constraints = Rc::new(RefCell::new(LayoutConstraints::new(iw, ih, true, true)));
        parent.add_child(ChildElement::leaf(
            tree.as_base_widget(),
            Rc::clone(&constraints),
        ))?;

        Ok(Self {
            widget_id,
            tree,
            lifecycle,
            parent,
            constraints,
            state,
        })
    }

    pub fn add<'py>(slf: Bound<'py, Self>, path: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut t = this.tree.clone();
            let _ = t.add(path);
            t.redraw();
        }
        Ok(slf)
    }

    pub fn remove<'py>(slf: Bound<'py, Self>, path: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut t = this.tree.clone();
            if let Some(item) = t.find_item(path) {
                let _ = t.remove(&item);
                t.redraw();
            }
        }
        Ok(slf)
    }

    pub fn clear<'py>(slf: Bound<'py, Self>) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut t = this.tree.clone();
            t.clear();
            t.redraw();
        }
        Ok(slf)
    }

    pub fn expand<'py>(slf: Bound<'py, Self>, path: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut t = this.tree.clone();
            let _ = t.open(path, false);
            t.redraw();
        }
        Ok(slf)
    }

    pub fn collapse<'py>(slf: Bound<'py, Self>, path: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut t = this.tree.clone();
            let _ = t.close(path, false);
            t.redraw();
        }
        Ok(slf)
    }

    #[getter]
    pub fn selected_paths(&self) -> PyResult<Vec<String>> {
        self.ensure_alive()?;
        let items = self.tree.get_selected_items().unwrap_or_default();
        Ok(items
            .iter()
            .map(|it| {
                let raw = item_full_path(&self.tree, it);
                raw.strip_prefix("ROOT/").unwrap_or(&raw).to_string()
            })
            .collect())
    }

    #[getter]
    pub fn selected_path(&self) -> PyResult<Option<String>> {
        Ok(self.selected_paths()?.into_iter().next())
    }

    pub fn select<'py>(slf: Bound<'py, Self>, path: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            let mut t = this.tree.clone();
            let _ = t.select(path, false);
            t.redraw();
        }
        Ok(slf)
    }

    pub fn fill<'py>(slf: Bound<'py, Self>, fill: bool) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            this.constraints.borrow_mut().fill_main = fill;
            this.parent.request_relayout();
        }
        Ok(slf)
    }

    pub fn width<'py>(slf: Bound<'py, Self>, width: i32) -> PyResult<Bound<'py, Self>> {
        if width <= 0 {
            return Err(
                MfltkError::Layout(format!("TreeView width must be > 0, got {width}.")).into(),
            );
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
            return Err(
                MfltkError::Layout(format!("TreeView height must be > 0, got {height}.")).into(),
            );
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
            set_constraints_visible(
                &this.constraints,
                &this.tree.as_base_widget(),
                &this.parent,
                visible,
            );
        }
        Ok(slf)
    }

    pub fn tooltip<'py>(slf: Bound<'py, Self>, text: &str) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            set_widget_tooltip(&this.tree.as_base_widget(), text);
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

    pub fn on_select<'py>(
        slf: Bound<'py, Self>,
        callback: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, Self>> {
        {
            let this = slf.borrow();
            this.ensure_alive()?;
            if !callback.is_callable() {
                return Err(MfltkError::Callback(
                    "TreeView.on_select expects a callable accepting an Event parameter."
                        .to_string(),
                )
                .into());
            }
            this.state.borrow_mut().on_select = Some(callback.clone().unbind());
        }
        Ok(slf)
    }

    #[getter]
    pub fn bounds(&self) -> PyResult<(i32, i32, i32, i32)> {
        self.ensure_alive()?;
        let t = &self.tree;
        Ok((t.x(), t.y(), t.w(), t.h()))
    }

    #[getter]
    pub fn id(&self) -> PyResult<String> {
        self.ensure_alive()?;
        Ok(self.widget_id.clone())
    }
}

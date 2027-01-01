//! Máquinas de estado puras da experiência imersiva do Showcase.

use crate::features::showcase::domain::MediaAsset;

/// Limite padrão de itens de mídia por entrada (espelha `SHOWCASE_MEDIA_MAX_ITEMS`).
pub const MEDIA_MAX_ITEMS: usize = 8;
/// Intenção de abertura do preview de link (ms).
pub const HOVER_OPEN_DELAY_MS: u64 = 150;
/// Tolerância de fechamento do preview ao sair do link/preview (ms).
pub const HOVER_CLOSE_DELAY_MS: u64 = 200;
/// Distância mínima de arraste para mudar de quadro (px).
pub const DRAG_THRESHOLD_PX: f64 = 48.0;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CarouselState {
    active: usize,
    total: usize,
}

impl CarouselState {
    pub fn new(total: usize) -> Self {
        Self { active: 0, total }
    }

    pub fn active(&self) -> usize {
        self.active
    }

    pub fn total(&self) -> usize {
        self.total
    }

    pub fn is_empty(&self) -> bool {
        self.total == 0
    }

    pub fn has_multiple(&self) -> bool {
        self.total > 1
    }

    pub fn sync_total(&mut self, total: usize) {
        self.total = total;
        if total == 0 {
            self.active = 0;
        } else if self.active >= total {
            self.active = total - 1;
        }
    }

    pub fn go_to(&mut self, index: usize) -> bool {
        if index < self.total {
            self.active = index;
            true
        } else {
            false
        }
    }

    pub fn advance(&mut self) -> bool {
        if self.total == 0 {
            return false;
        }
        self.active = (self.active + 1) % self.total;
        true
    }

    pub fn previous(&mut self) -> bool {
        if self.total == 0 {
            return false;
        }
        self.active = (self.active + self.total - 1) % self.total;
        true
    }

    pub fn handle_drag(&mut self, delta_x: f64) -> bool {
        if !self.has_multiple() {
            return false;
        }
        if delta_x <= -DRAG_THRESHOLD_PX {
            self.advance()
        } else if delta_x >= DRAG_THRESHOLD_PX {
            self.previous()
        } else {
            false
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoverPreviewPhase {
    #[default]
    Closed,
    WaitingOpen,
    Open,
    WaitingClose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverEvent {
    PointerEnterLink,
    PointerLeaveLink,
    PointerEnterPreview,
    PointerLeavePreview,
    Focus,
    Blur,
    Escape,
    TouchTap,
    OpenTimeout,
    CloseTimeout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoverTransition {
    None,
    ScheduleOpen(u64),
    CancelOpen,
    Open,
    ScheduleClose(u64),
    CancelClose,
    Close,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HoverPreviewState {
    phase: HoverPreviewPhase,
    pointer_on_link: bool,
    pointer_on_preview: bool,
    focus_inside: bool,
    touch_pinned: bool,
}

impl HoverPreviewState {
    pub fn phase(&self) -> HoverPreviewPhase {
        self.phase
    }

    pub fn is_open(&self) -> bool {
        self.phase == HoverPreviewPhase::Open
    }

    pub fn reduce(&mut self, event: HoverEvent) -> HoverTransition {
        match event {
            HoverEvent::PointerEnterLink => {
                self.pointer_on_link = true;
                if self.phase == HoverPreviewPhase::Open {
                    HoverTransition::None
                } else if self.phase == HoverPreviewPhase::WaitingClose {
                    self.phase = HoverPreviewPhase::Open;
                    HoverTransition::CancelClose
                } else if self.phase == HoverPreviewPhase::Closed {
                    self.phase = HoverPreviewPhase::WaitingOpen;
                    HoverTransition::ScheduleOpen(HOVER_OPEN_DELAY_MS)
                } else {
                    HoverTransition::None
                }
            }
            HoverEvent::PointerLeaveLink => {
                self.pointer_on_link = false;
                if self.pointer_on_preview || self.focus_inside || self.touch_pinned {
                    HoverTransition::None
                } else if self.phase == HoverPreviewPhase::WaitingOpen {
                    self.phase = HoverPreviewPhase::Closed;
                    HoverTransition::CancelOpen
                } else if self.phase == HoverPreviewPhase::Open {
                    self.phase = HoverPreviewPhase::WaitingClose;
                    HoverTransition::ScheduleClose(HOVER_CLOSE_DELAY_MS)
                } else {
                    HoverTransition::None
                }
            }
            HoverEvent::PointerEnterPreview => {
                self.pointer_on_preview = true;
                if self.phase == HoverPreviewPhase::Open {
                    HoverTransition::None
                } else {
                    self.phase = HoverPreviewPhase::Open;
                    HoverTransition::Open
                }
            }
            HoverEvent::PointerLeavePreview => {
                self.pointer_on_preview = false;
                if self.pointer_on_link || self.focus_inside || self.touch_pinned {
                    HoverTransition::None
                } else if self.phase == HoverPreviewPhase::Open {
                    self.phase = HoverPreviewPhase::WaitingClose;
                    HoverTransition::ScheduleClose(HOVER_CLOSE_DELAY_MS)
                } else {
                    HoverTransition::None
                }
            }
            HoverEvent::Focus => {
                self.focus_inside = true;
                if self.phase == HoverPreviewPhase::Open {
                    HoverTransition::None
                } else {
                    self.phase = HoverPreviewPhase::Open;
                    HoverTransition::Open
                }
            }
            HoverEvent::Blur => {
                self.focus_inside = false;
                self.finish_close_if_unpinned()
            }
            HoverEvent::Escape => {
                self.pointer_on_link = false;
                self.pointer_on_preview = false;
                self.focus_inside = false;
                self.touch_pinned = false;
                self.phase = HoverPreviewPhase::Closed;
                HoverTransition::Close
            }
            HoverEvent::TouchTap => {
                self.touch_pinned = !self.touch_pinned;
                if self.touch_pinned {
                    self.phase = HoverPreviewPhase::Open;
                    HoverTransition::Open
                } else {
                    self.finish_close_if_unpinned()
                }
            }
            HoverEvent::OpenTimeout => {
                if self.phase == HoverPreviewPhase::WaitingOpen {
                    self.phase = HoverPreviewPhase::Open;
                    HoverTransition::Open
                } else {
                    HoverTransition::None
                }
            }
            HoverEvent::CloseTimeout => {
                if self.phase == HoverPreviewPhase::WaitingClose {
                    self.phase = HoverPreviewPhase::Closed;
                    HoverTransition::Close
                } else {
                    HoverTransition::None
                }
            }
        }
    }

    fn finish_close_if_unpinned(&mut self) -> HoverTransition {
        if self.pointer_on_link || self.pointer_on_preview || self.focus_inside || self.touch_pinned
        {
            HoverTransition::None
        } else if self.phase == HoverPreviewPhase::Open {
            self.phase = HoverPreviewPhase::Closed;
            HoverTransition::Close
        } else if self.phase == HoverPreviewPhase::WaitingOpen {
            self.phase = HoverPreviewPhase::Closed;
            HoverTransition::CancelOpen
        } else {
            HoverTransition::None
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MediaEditorState {
    items: Vec<MediaAsset>,
}

impl MediaEditorState {
    pub fn new(items: Vec<MediaAsset>) -> Self {
        let mut state = Self { items };
        state.renumber();
        state
    }

    pub fn items(&self) -> &[MediaAsset] {
        &self.items
    }

    pub fn into_items(self) -> Vec<MediaAsset> {
        self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn can_add(&self, max_items: usize) -> bool {
        self.items.len() < max_items
    }

    pub fn add(&mut self, asset: MediaAsset, max_items: usize) -> bool {
        if !self.can_add(max_items) {
            return false;
        }
        self.items.push(asset);
        self.renumber();
        true
    }

    pub fn remove(&mut self, index: usize) -> bool {
        if index >= self.items.len() {
            return false;
        }
        self.items.remove(index);
        self.renumber();
        true
    }

    pub fn update(&mut self, index: usize, asset: MediaAsset) -> bool {
        let Some(slot) = self.items.get_mut(index) else {
            return false;
        };
        *slot = asset;
        self.renumber();
        true
    }

    pub fn move_up(&mut self, index: usize) -> bool {
        if index == 0 || index >= self.items.len() {
            return false;
        }
        self.items.swap(index - 1, index);
        self.renumber();
        true
    }

    pub fn move_down(&mut self, index: usize) -> bool {
        if index + 1 >= self.items.len() {
            return false;
        }
        self.items.swap(index, index + 1);
        self.renumber();
        true
    }

    fn renumber(&mut self) {
        for (index, asset) in self.items.iter_mut().enumerate() {
            asset.position = index as u16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carousel_wraps_and_handles_empty() {
        let mut empty = CarouselState::new(0);
        assert!(empty.is_empty());
        assert!(!empty.advance());
        assert!(!empty.previous());
        assert!(!empty.go_to(0));

        let mut state = CarouselState::new(3);
        assert_eq!(state.active(), 0);
        assert!(state.advance());
        assert_eq!(state.active(), 1);
        assert!(state.previous());
        assert_eq!(state.active(), 0);
        assert!(state.previous());
        assert_eq!(state.active(), 2);
        assert!(state.go_to(1));
        assert_eq!(state.active(), 1);
        assert!(!state.go_to(3));

        state.sync_total(1);
        assert_eq!(state.active(), 0);
        state.sync_total(0);
        assert_eq!(state.active(), 0);
    }

    #[test]
    fn carousel_drag_threshold_changes_only_with_multiple() {
        let mut single = CarouselState::new(1);
        assert!(!single.handle_drag(100.0));
        assert!(!single.handle_drag(-100.0));

        let mut state = CarouselState::new(3);
        assert!(state.handle_drag(-50.0));
        assert_eq!(state.active(), 1);
        assert!(state.handle_drag(50.0));
        assert_eq!(state.active(), 0);
        assert!(!state.handle_drag(10.0));
        assert_eq!(state.active(), 0);
    }

    #[test]
    fn hover_intent_open_and_close_flow() {
        let mut state = HoverPreviewState::default();
        assert_eq!(state.phase(), HoverPreviewPhase::Closed);
        assert_eq!(
            state.reduce(HoverEvent::PointerEnterLink),
            HoverTransition::ScheduleOpen(HOVER_OPEN_DELAY_MS)
        );
        assert_eq!(state.phase(), HoverPreviewPhase::WaitingOpen);
        assert_eq!(state.reduce(HoverEvent::OpenTimeout), HoverTransition::Open);
        assert!(state.is_open());
        assert_eq!(
            state.reduce(HoverEvent::PointerLeaveLink),
            HoverTransition::ScheduleClose(HOVER_CLOSE_DELAY_MS)
        );
        assert_eq!(state.phase(), HoverPreviewPhase::WaitingClose);
        assert_eq!(
            state.reduce(HoverEvent::CloseTimeout),
            HoverTransition::Close
        );
        assert_eq!(state.phase(), HoverPreviewPhase::Closed);
    }

    #[test]
    fn hover_safe_bridge_keeps_preview_open() {
        let mut state = HoverPreviewState::default();
        state.reduce(HoverEvent::PointerEnterLink);
        state.reduce(HoverEvent::OpenTimeout);
        state.reduce(HoverEvent::PointerLeaveLink);
        assert_eq!(
            state.reduce(HoverEvent::PointerEnterPreview),
            HoverTransition::Open
        );
        assert!(state.is_open());
        assert_eq!(
            state.reduce(HoverEvent::PointerLeaveLink),
            HoverTransition::None
        );
        assert_eq!(
            state.reduce(HoverEvent::PointerEnterLink),
            HoverTransition::None
        );
        assert_eq!(
            state.reduce(HoverEvent::PointerLeavePreview),
            HoverTransition::None
        );
        assert_eq!(
            state.reduce(HoverEvent::PointerLeaveLink),
            HoverTransition::ScheduleClose(HOVER_CLOSE_DELAY_MS)
        );
    }

    #[test]
    fn hover_leave_before_open_cancels_timer() {
        let mut state = HoverPreviewState::default();
        state.reduce(HoverEvent::PointerEnterLink);
        assert_eq!(
            state.reduce(HoverEvent::PointerLeaveLink),
            HoverTransition::CancelOpen
        );
        assert_eq!(state.reduce(HoverEvent::OpenTimeout), HoverTransition::None);
        assert_eq!(state.phase(), HoverPreviewPhase::Closed);
    }

    #[test]
    fn hover_focus_touch_and_escape() {
        let mut state = HoverPreviewState::default();
        assert_eq!(state.reduce(HoverEvent::Focus), HoverTransition::Open);
        assert!(state.is_open());
        assert_eq!(state.reduce(HoverEvent::Blur), HoverTransition::Close);
        assert_eq!(state.reduce(HoverEvent::TouchTap), HoverTransition::Open);
        assert!(state.is_open());
        assert_eq!(state.reduce(HoverEvent::TouchTap), HoverTransition::Close);
        assert_eq!(
            state.reduce(HoverEvent::PointerEnterLink),
            HoverTransition::ScheduleOpen(HOVER_OPEN_DELAY_MS)
        );
        assert_eq!(state.reduce(HoverEvent::Escape), HoverTransition::Close);
        assert_eq!(state.phase(), HoverPreviewPhase::Closed);
    }

    #[test]
    fn hover_waiting_close_reenter_cancels_close() {
        let mut state = HoverPreviewState::default();
        state.reduce(HoverEvent::PointerEnterLink);
        state.reduce(HoverEvent::OpenTimeout);
        state.reduce(HoverEvent::PointerLeaveLink);
        assert_eq!(
            state.reduce(HoverEvent::PointerEnterLink),
            HoverTransition::CancelClose
        );
        assert!(state.is_open());
        assert_eq!(
            state.reduce(HoverEvent::CloseTimeout),
            HoverTransition::None
        );
    }

    #[test]
    fn media_editor_adds_reorders_updates_and_removes() {
        let mut state = MediaEditorState::new(vec![MediaAsset::photo("/a.webp", "A")]);
        assert_eq!(state.len(), 1);
        assert!(state.can_add(2));
        assert!(state.add(MediaAsset::photo("/b.webp", "B"), 2));
        assert!(!state.add(MediaAsset::photo("/c.webp", "C"), 2));
        assert_eq!(state.items()[1].position, 1);
        assert!(state.move_up(1));
        assert_eq!(state.items()[0].url, "/b.webp");
        assert!(!state.move_up(0));
        assert!(state.move_down(0));
        assert!(!state.move_down(1));
        assert!(!state.move_down(2));
        let mut updated = state.items()[0].clone();
        updated.alt_text = "Atualizado".into();
        assert!(state.update(0, updated));
        assert!(!state.update(9, MediaAsset::default()));
        assert_eq!(state.items()[0].alt_text, "Atualizado");
        assert!(state.remove(1));
        assert!(!state.remove(9));
        assert_eq!(state.len(), 1);
        assert_eq!(state.items()[0].position, 0);
        let empty = MediaEditorState::default();
        assert!(empty.is_empty());
        assert_eq!(empty.into_items().len(), 0);
    }
}

//! Headless part host for 6 workbench regions, landmark focus ring, and `RovingTabIndex` (`FF-058`, `FF-068`).

pub use crate::shell::{PART_PANE_ID_BASE, PART_REGION_COUNT, PartRegion};
use crate::{LayoutTree, PaneKind, RenderBudget, RenderGuard, SurfaceError};

/// Report that [`PartViewHost::flush_dirty`] returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PartFlushReport {
    /// Paint status per region for this flush; [`PartRegion::slot_index`] indexes each slot.
    pub painted: [bool; PART_REGION_COUNT],
    /// Hidden dirty regions that this flush skips; dirty flags stay latched.
    pub skipped_hidden: [bool; PART_REGION_COUNT],
    /// Number of visible dirty regions that this flush paints.
    pub painted_count: usize,
    /// Number of hidden dirty regions that this flush skips.
    pub skipped_hidden_count: usize,
}

impl PartFlushReport {
    /// Returns `true` when this flush paints `region`.
    pub const fn was_painted(&self, region: PartRegion) -> bool {
        self.painted[region.slot_index()]
    }

    /// Returns `true` when `region` stays dirty because it is hidden.
    pub const fn was_skipped_hidden(&self, region: PartRegion) -> bool {
        self.skipped_hidden[region.slot_index()]
    }
}

/// Concrete 6-slot host that records dirty state for workbench regions.
///
/// Hidden regions keep dirty flags latched until they become visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartViewHost {
    visible: [bool; PART_REGION_COUNT],
    dirty: [bool; PART_REGION_COUNT],
    paint_counts: [u64; PART_REGION_COUNT],
}

impl Default for PartViewHost {
    fn default() -> Self {
        Self::new()
    }
}

impl PartViewHost {
    /// Creates a clean 6-slot host with default `1440 px` `ThreadFirst` visibility.
    pub fn new() -> Self {
        Self::for_layout(&LayoutTree::new(1440), false)
    }

    /// Creates a clean 6-slot host synced to `layout` and `kiosk_tv`.
    pub fn for_layout(layout: &LayoutTree, kiosk_tv: bool) -> Self {
        let mut host = Self {
            visible: [false; PART_REGION_COUNT],
            dirty: [false; PART_REGION_COUNT],
            paint_counts: [0; PART_REGION_COUNT],
        };
        host.sync_visibility(layout, kiosk_tv);
        host.dirty = [false; PART_REGION_COUNT];
        host
    }

    /// Synchronizes region visibility from `layout` and `kiosk_tv`.
    ///
    /// On TV kiosks (`kiosk_tv = true`), only [`PartRegion::StatusBar`] stays visible (`INV-SURF-10`).
    /// Regions that change from hidden to visible become dirty and repaint.
    /// Regions that change from visible to hidden keep prior dirty state latched.
    pub fn sync_visibility(&mut self, layout: &LayoutTree, kiosk_tv: bool) {
        let next = if kiosk_tv {
            [false, false, false, false, false, true]
        } else {
            let metrics = layout.metrics();
            let diff_visible = layout
                .panes
                .iter()
                .any(|p| p.kind == PaneKind::DiffReview && p.visible);
            let term_visible = layout
                .panes
                .iter()
                .any(|p| p.kind == PaneKind::Terminal && p.visible);
            [
                true,                   // TopBar
                metrics.left_rail_open, // WorkspaceRail
                true,                   // MainStage
                diff_visible,           // DiffDrawer
                term_visible,           // TerminalDock
                true,                   // StatusBar
            ]
        };

        for ((vis, dirty), next_vis) in self.visible.iter_mut().zip(self.dirty.iter_mut()).zip(next)
        {
            if !*vis && next_vis {
                *dirty = true;
            }
            *vis = next_vis;
        }
    }

    /// Returns `true` when `region` is visible.
    pub const fn is_visible(&self, region: PartRegion) -> bool {
        self.visible[region.slot_index()]
    }

    /// Returns `true` when `region` has a latched dirty flag.
    pub const fn is_dirty(&self, region: PartRegion) -> bool {
        self.dirty[region.slot_index()]
    }

    /// Returns the total paint count for `region` across its lifetime.
    pub const fn paint_count(&self, region: PartRegion) -> u64 {
        self.paint_counts[region.slot_index()]
    }

    /// Returns `true` when any region has a latched dirty flag.
    pub fn any_dirty(&self) -> bool {
        self.dirty.iter().any(|&d| d)
    }

    /// Marks `region` dirty. The flag stays latched while the region is hidden.
    pub fn mark_dirty(&mut self, region: PartRegion) {
        self.dirty[region.slot_index()] = true;
    }

    /// Marks all six workbench regions dirty.
    pub fn mark_all_dirty(&mut self) {
        self.dirty = [true; PART_REGION_COUNT];
    }

    /// Returns all visible regions in landmark order.
    pub fn visible_regions(&self) -> Vec<PartRegion> {
        PartRegion::ALL
            .iter()
            .copied()
            .filter(|&r| self.is_visible(r))
            .collect()
    }

    /// Returns all regions with a latched dirty flag.
    pub fn dirty_regions(&self) -> Vec<PartRegion> {
        PartRegion::ALL
            .iter()
            .copied()
            .filter(|&r| self.is_dirty(r))
            .collect()
    }

    /// Flushes visible dirty regions to `guard`. Does not reset cycle counters.
    ///
    /// Hidden dirty regions stay latched. [`PartFlushReport::skipped_hidden`] counts them.
    /// Stops on the first [`RenderGuard::assert_budget`] error and restores that slot's dirty bit and count.
    pub fn flush_dirty(
        &mut self,
        guard: &mut dyn RenderGuard,
        budget: &RenderBudget,
    ) -> Result<PartFlushReport, SurfaceError> {
        let mut report = PartFlushReport::default();
        for region in PartRegion::ALL {
            let idx = region.slot_index();
            if !self.dirty[idx] {
                continue;
            }
            if !self.visible[idx] {
                report.skipped_hidden[idx] = true;
                report.skipped_hidden_count = report.skipped_hidden_count.saturating_add(1);
                continue;
            }
            let prev_count = self.paint_counts[idx];
            self.dirty[idx] = false;
            self.paint_counts[idx] = prev_count.saturating_add(1);
            guard.record_paint(region.pane_id(), region.default_pane_kind(), 1);
            if let Err(err) = guard.assert_budget(region.pane_id(), budget) {
                self.dirty[idx] = true;
                self.paint_counts[idx] = prev_count;
                return Err(err);
            }
            report.painted[idx] = true;
            report.painted_count = report.painted_count.saturating_add(1);
        }
        Ok(report)
    }
}

fn dedup_regions(regions: Vec<PartRegion>) -> Vec<PartRegion> {
    let mut out = Vec::with_capacity(regions.len().min(PART_REGION_COUNT));
    for region in regions {
        if !out.contains(&region) {
            out.push(region);
        }
    }
    out
}

/// Deterministic `F6` / `Shift+F6` focus cycle over visible [`PartRegion`] slots.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FocusRegionRing {
    order: Vec<PartRegion>,
    active: Option<PartRegion>,
}

impl FocusRegionRing {
    /// Creates a focus ring over `order` and selects the first region when non-empty.
    pub fn new(order: Vec<PartRegion>) -> Self {
        let order = dedup_regions(order);
        let active = order.first().copied();
        Self { order, active }
    }

    /// Creates a focus ring for the visible regions in `host`.
    pub fn from_host(host: &PartViewHost) -> Self {
        Self::new(host.visible_regions())
    }

    /// Replaces the landmark order and keeps focus on the active region if still visible.
    pub fn sync_visible(&mut self, visible: Vec<PartRegion>) {
        let visible = dedup_regions(visible);
        let keep = self.active.filter(|r| visible.contains(r));
        self.active = keep.or_else(|| visible.first().copied());
        self.order = visible;
    }

    /// Returns the active landmark region, if any.
    pub const fn current(&self) -> Option<PartRegion> {
        self.active
    }

    /// Returns the visible landmark order.
    pub fn regions(&self) -> &[PartRegion] {
        &self.order
    }

    /// Returns the number of regions in the ring.
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// Returns `true` when no visible landmark regions exist.
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Sets focus directly to `region` when it is present in the ring.
    pub fn set_active(&mut self, region: PartRegion) -> bool {
        if self.order.contains(&region) {
            self.active = Some(region);
            true
        } else {
            false
        }
    }

    /// Advances focus forward (`reverse = false`) or backward (`reverse = true`) with wraparound.
    pub fn cycle(&mut self, reverse: bool) -> Option<PartRegion> {
        let len = self.order.len();
        if len == 0 {
            self.active = None;
            return None;
        }
        let next_idx = match self
            .active
            .and_then(|r| self.order.iter().position(|&item| item == r))
        {
            None => 0,
            Some(idx) if reverse => {
                if idx == 0 {
                    len - 1
                } else {
                    idx - 1
                }
            }
            Some(idx) => {
                if idx + 1 >= len {
                    0
                } else {
                    idx + 1
                }
            }
        };
        let next = self.order[next_idx];
        self.active = Some(next);
        Some(next)
    }
}

/// Focus-index controller for `tabindex`. Supports empty, single-item, shrink, and `0 -> N` transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RovingTabIndex {
    len: usize,
    current: Option<usize>,
}

impl RovingTabIndex {
    /// Creates a [`RovingTabIndex`] over `len` items.
    pub const fn new(len: usize) -> Self {
        Self {
            len,
            current: if len == 0 { None } else { Some(0) },
        }
    }

    /// Returns the item count.
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` when the index tracks zero items.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the active item index, or `None` when empty.
    pub const fn current(&self) -> Option<usize> {
        self.current
    }

    /// Updates the item count. Keeps the active index or clamps it to `new_len - 1`.
    pub fn set_len(&mut self, new_len: usize) {
        self.len = new_len;
        if new_len == 0 {
            self.current = None;
        } else {
            match self.current {
                None => self.current = Some(0),
                Some(idx) if idx >= new_len => self.current = Some(new_len - 1),
                Some(_) => {}
            }
        }
    }

    /// Selects `idx` when it lies within `0..len`.
    pub fn select(&mut self, idx: usize) -> Option<usize> {
        if idx < self.len {
            self.current = Some(idx);
            Some(idx)
        } else {
            None
        }
    }

    /// Moves focus to the next item with wraparound.
    pub fn move_next(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            return None;
        }
        let next = match self.current {
            Some(idx) if idx + 1 < self.len => idx + 1,
            _ => 0,
        };
        self.current = Some(next);
        Some(next)
    }

    /// Moves focus to the previous item with wraparound.
    pub fn move_prev(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            return None;
        }
        let prev = match self.current {
            Some(0) => self.len - 1,
            Some(idx) if idx < self.len => idx - 1,
            _ => 0,
        };
        self.current = Some(prev);
        Some(prev)
    }

    /// Moves focus to the first item when non-empty.
    pub fn move_home(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            None
        } else {
            self.current = Some(0);
            Some(0)
        }
    }

    /// Moves focus to the last item when non-empty.
    pub fn move_end(&mut self) -> Option<usize> {
        if self.len == 0 {
            self.current = None;
            None
        } else {
            let last = self.len - 1;
            self.current = Some(last);
            Some(last)
        }
    }
}

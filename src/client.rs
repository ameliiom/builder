//! The client: while a shape waits for its second block, the blocks it would fill are outlined as
//! the game outlines the block you aim at, from the first block to where your next one would go.
use crate::kit;
use crate::shape::{self, Mode, Pos};
use mod_api::{ClientHost, CrosshairTarget, Host, HostBlockStates, RenderLevelStage, RenderLevelStageEvent};
#[allow(unused_imports)]
use mod_api::prelude::*;
use std::sync::Mutex;

/// The waiting shape: first block, mode, size.
static START: Mutex<Option<(Pos, Mode, usize)>> = Mutex::new(None);

pub fn start(at: Option<(Pos, Mode, usize)>) {
    *START.lock().unwrap_or_else(|e| e.into_inner()) = at;
}

/// The player's mode, as the server last said.
static MODE: Mutex<Mode> = Mutex::new(Mode::Off);

pub fn mode(mode: Mode) {
    *MODE.lock().unwrap_or_else(|e| e.into_inner()) = mode;
}

/// The item drawn in the mark for a mode: a rail for a line, a wall for a wall, a carpet for a
/// floor; nothing when off.
pub fn mark_icon(mode: Mode) -> Option<&'static str> {
    match mode {
        Mode::Off => None,
        Mode::Line => Some("minecraft:rail"),
        Mode::Wall => Some("minecraft:cobblestone_wall"),
        Mode::Floor => Some("minecraft:white_carpet"),
    }
}

/// The mode's mark: the game's right off-hand slot beside the hotbar (where a left-handed player's
/// off hand sits) with the mode's icon in it, while a mode is on.
pub fn draw_mark(host: &dyn ClientHost, draw: &mut dyn mod_api::DrawContext) {
    let mode = *MODE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(icon) = mark_icon(mode) else { return };
    let Some(item) = mod_api::Identifier::parse(icon).ok().and_then(|k| host.item_key(&k)) else { return };
    let [w, h] = draw.size();
    let (x, y) = ((w / 2.0 + 91.0).round(), h - 23.0);
    let _ = draw.gui_paint(&[mod_api::GuiDraw::Sprite {
        sprite: "hud/hotbar_offhand_right".into(),
        x: x as i32,
        y: y as i32,
        w: 29,
        h: 24,
        region: None,
        color: 0xFFFF_FFFF,
        blend: mod_api::client::hud_layout::Blend::Textured,
    }]);
    draw.item(item, [x + 10.0, y + 4.0], 16.0);
}

/// Where a block placed on the aimed face would go: the aimed block itself when it is
/// replaceable (grass, snow), else the block beside the face.
fn next_block(host: &dyn ClientHost) -> Option<Pos> {
    let Some(CrosshairTarget::Block { pos, state, hit }) = host.crosshair_target() else { return None };
    let read: &dyn Host = host;
    let p = [pos.x, pos.y, pos.z];
    if read.block_states().replaceable(state) == Some(true) {
        return Some(p);
    }
    Some([p[0] + hit.face[0], p[1] + hit.face[1], p[2] + hit.face[2]])
}

pub fn draw(host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !matches!(event.stage, RenderLevelStage::AfterTranslucentBlocks) {
        return;
    }
    let Some((first, mode, size)) = *START.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    let Some(end) = next_block(host) else { return };
    let lines = kit::outline::lines(shape::fill(mode, first, end, size).into_iter().filter(|p| *p != first));
    if !lines.is_empty()
        && let Err(e) = event.draw.lines(&lines)
    {
        eprintln!("[builder] drawing the preview: {e:?}");
    }
}

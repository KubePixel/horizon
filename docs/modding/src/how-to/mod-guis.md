# Mod GUIs: menus without the inventory, buttons, widgets and client-only screens

A mod GUI is one of two things. A **menu** has a server half (slots, data slots, buttons, validity) and a
client screen that shows it. A **client-only screen** has no server half at all. This page lists what each
gives you and how to wire it. The old `Screen` value and the block's `screen` hook keep working unchanged:
everything here is added beside them.

## Menus with no player inventory, or one placed by the menu type

A content menu type (`data/<id>/horizon/menu/<name>.json`, [content mods](content-mods.md#menu-types)) says
where the player's 36 inventory slots show:

```json
{ "slots": 9, "player_inventory": false }
{ "slots": 9, "player_inventory": { "x": 8, "y": 40 } }
```

- `false`: no player inventory. The client screen draws no inventory slots and no "Inventory" label. On the
  server the menu still lists the 36 slots after the container's (the packets keep vanilla's indices), but they
  are hidden slots: a click on them does nothing, a shift-click from the container never fills them, and a
  shift-click on them moves nothing. Container slots keep their indices from 0.
- `{ "x", "y" }`: the inventory's left column and first row in GUI pixels from the screen's top left, in place
  of `Screen::inventory_x` and `inventory_y`. The declaration wins over the `Screen` the hook returns.
- Left out (or `true`): the screen's own place, as before.

A menu with no container slots at all is declared with `"slots": 0` (0 to 256). Use it with
`"player_inventory": false` for a settings or info menu that is only buttons and data slots.

## Data slots and buttons without a block

A block's menu keeps its block entity's `data` as the data slots and `menu_button` as the button route. A menu
`PlayerRef::open_mod_menu` opened has no block entity, so it has two more routes:

- **Data slots (server to client).** `ServerHost::menu_set_data(uuid, window, id, value)` sets data slot `id`
  (below the type's `data_slots`) of the player's open menu and sends it as `ContainerSetData`. The client
  reads all of them with `ClientHost::screen_data()`.
- **Buttons (client to server).** A client screen calls `MenuRef::click_button(id)` (from `screen_click`,
  a key or a widget's `Outcome::Pressed`). The server checks what vanilla's `handleContainerButtonClick`
  checks: the window is the player's open menu, the player is not a spectator, and the menu is still valid
  (`menu_still_valid`). Then it asks the `MenuPart` of the menu type:

```rust,ignore
#[mod_api::horizon_part]
impl MenuPart for Settings {
    fn menu_button_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickedEvent<'_>) {
        // event.menu, event.player, event.window, event.id
        host.menu_set_data(event.player, event.window, 0, event.id as i16);
    }
}
```

Attach it with `r.menu_part("mymod:settings", Settings)`. The hook is asked only when the part exists; a
press for a window the player does not have open, or from a spectator, never reaches it.

## Widgets on a mod screen

`mod_api::client::widgets::Widgets` is the one widget group: **buttons**, **checkboxes**, **sliders** and
**text fields**, each drawn with the game's own sprites (`DrawContext::widget_button`, `widget_checkbox`,
`widget_slider`, `widget_text_field`). Add them in the order Tab should reach them, draw the group in
`screen_render_post`, and feed it `screen_mouse_button_pressed_pre`, `screen_mouse_dragged_pre`,
`screen_mouse_button_released_pre`, `screen_key_pressed_pre` and `screen_char_typed_pre`. Each call returns an
`Outcome`: `Pressed` (button), `Toggled` (checkbox), `Slid` (slider: press, drag, left and right arrows),
`Changed` and `Submitted` (text field). Focus, Tab, Shift+Tab, Enter and Space work for all of them, the
controller's focus records each widget, and the narrator reads each (a checkbox as `Checkbox`, a slider as
`AbstractSliderButton`, a field as `EditBox`).

Labels and item icons are plain drawing: `DrawContext::text` and `item_stack` / `item`. A screen part draws them
itself, so they are not widgets and take no focus.

## Client-only screens

A screen with no menu (a settings or info screen opened by a key or an item use) is opened from client mod
code:

- `ClientHost::mod_screen_open("mymod")` opens it over the world (false over another screen, a book, a dialog,
  while loading, and on a server). Its screen id is `mod`; check `mod_screen()` is yours before drawing.
- It draws in `screen_render_post`, and takes clicks, scroll, keys and typing through the screen hooks above.
- Escape closes it, as does `mod_screen_close("mymod")`. A gamepad closes it with B or Start.
- `mod_screen_set_pauses("mymod", true)` makes it pause a single-player game while it is open, as the pause
  menu does. The default is not to pause (as the inventory does not). It never pauses a published or
  split-screen game, and the setting ends with the screen.

## What this does not do

- A menu type cannot remove vanilla's 36 hidden slots from the packets: indices after the container's stay
  reserved. A client that is not Horizon's never gets a mod menu at all.
- Vanilla's number-key swap with the hotbar is still the inventory's own click, not a menu slot.

# Generated from Spectra's Rust config types (107). Do not edit by hand:
# run spectra-org/shell/tools/nix-options/gen (the test spectra-org/shell/crates/spectra/tests/nix_options.rs
# fails while this file and the Rust types differ).
{ lib, o }:
let
  t = lib.types;
  d.Away = t.enum [ "show" "hide" ];
  d.Bar = t.submodule { options = {
    look = o.opt { type = d.BarLook; description = "`devices`: a devices glyph with the count in reach under it (CE2);\n`main`: the first device's glyph with a count badge (CE1)."; rust = "devices"; };
  }; };
  d.BarLook = t.enum [ "devices" "main" ];
  d.Decorations = t.enum [ "auto" "app" "system" "none" ];
  d.Menu = t.submodule { options = {
    away = o.opt { type = d.Away; description = "Paired devices out of reach: `show` (dimmed, at the end) or `hide`.\nThe window always lists them."; rust = "show"; };
    max_rows = o.opt { type = (t.ints.between 1 20); description = "Device rows at most; past it the last row is \"n more in Connect\"."; rust = 6; };
  }; };
  d.Sms = t.submodule { options = {
    messages = o.opt { type = (t.ints.between 1 500); description = "How many messages of a conversation are asked of the phone at once\n(more come when you scroll back)."; rust = 30; };
  }; };
  d.Window = t.submodule { options = {
    decorations = o.opt { type = d.Decorations; description = "The window's title bar and buttons (`auto`: its own buttons on a\nfloating desktop, none on a tiling one)."; rust = "auto"; };
  }; };
in
{
  bar = o.opt { type = d.Bar; description = "`[bar]`: Spectra's connect bar entry."; rust = { look = "devices"; }; };
  devices = o.opt { type = (t.listOf t.str); description = "Optional: a fixed order of the paired devices in Spectra's menu, the\nwindow and the lock, instead of the runtime one (the main device picked\nin the window or with `spectra-connect main`, then the most recently in\nreach, then by name). Names (any case) or ids, `\"*\"` the rest by name;\na paired device none of them names is left out. While it names a\ndevice, no main device can be picked. A command without a device goes\nto the first one in reach in the order."; rust = [ "*" ]; };
  enable = o.opt { type = t.bool; description = "Use the connect app (on where it is installed unless set)."; rust = true; };
  menu = o.opt { type = d.Menu; description = "`[menu]`: Spectra's connect menu (the bar entry's popout)."; rust = { away = "show"; max_rows = 6; }; };
  sms = o.opt { type = d.Sms; description = "`[sms]`: the conversations."; rust = { messages = 30; }; };
  window = o.opt { type = d.Window; description = "`[window]`: the window."; rust = { decorations = "auto"; }; };
}

# Generated from Spectra's Rust config types (107). Do not edit by hand:
# run spectra-org/shell/tools/nix-options/gen (the test spectra-org/shell/crates/spectra/tests/nix_options.rs
# fails while this file and the Rust types differ).
{ lib, o }:
let
  t = lib.types;
  d.Sms = t.submodule { options = {
    messages = o.opt { type = (t.ints.between 1 500); description = "How many messages of a conversation are asked of the phone at once\n(more come when you scroll back)."; rust = 30; };
  }; };
in
{
  device = o.opt { type = t.str; description = "The device a command goes to when none is named: its name or id.\nEmpty: the one paired device in reach."; rust = ""; };
  enable = o.opt { type = t.bool; description = "Use the connect app (on where it is installed unless set)."; rust = true; };
  sms = o.opt { type = d.Sms; description = "`[sms]`: the conversations."; rust = { messages = 30; }; };
}

-- Spectra's colours for Hyprland, written by spectra-theming. Your
-- hyprland.lua loads it after its own settings with pcall(dofile, …), which
-- leaves your colours when it is missing.
hl.config({
  general = {
    col = {
      active_border = "rgba({{base0D-hex}}ee)",
      inactive_border = "rgba({{base02-hex}}aa)",
    },
  },
})

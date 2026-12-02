# Spectra's colours for fish as terminal colour names (116, `colours =
# "ansi"`): the terminal's live palette (kitty, themed by Spectra) recolours
# what is already printed. fish has names for the 16 colours only, so the
# base16 extras take the nearest: base09 → yellow, base0F → brwhite (base07),
# base02 → brblack (base03). The prompt hook sources it and undoes it.
__spectra_theming_set fish_color_normal normal
__spectra_theming_set fish_color_command blue
__spectra_theming_set fish_color_keyword red
__spectra_theming_set fish_color_quote green
__spectra_theming_set fish_color_redirection magenta
__spectra_theming_set fish_color_end yellow
__spectra_theming_set fish_color_error red
__spectra_theming_set fish_color_param brwhite
__spectra_theming_set fish_color_option green
__spectra_theming_set fish_color_comment brblack
__spectra_theming_set fish_color_gray brblack
__spectra_theming_set fish_color_selection magenta --background=brblack
__spectra_theming_set fish_color_search_match --background=brblack
__spectra_theming_set fish_color_operator magenta
__spectra_theming_set fish_color_escape red
__spectra_theming_set fish_color_autosuggestion brblack
__spectra_theming_set fish_color_cancel red
__spectra_theming_set fish_color_cwd yellow
__spectra_theming_set fish_color_user cyan
__spectra_theming_set fish_color_host blue
__spectra_theming_set fish_color_host_remote green
__spectra_theming_set fish_color_status red
__spectra_theming_set fish_pager_color_progress brblack
__spectra_theming_set fish_pager_color_prefix magenta
__spectra_theming_set fish_pager_color_completion normal
__spectra_theming_set fish_pager_color_description brblack

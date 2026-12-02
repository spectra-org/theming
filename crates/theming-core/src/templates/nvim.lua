-- Spectra's colours for Neovim, written by spectra-theming. Your config
-- runs it when it changes (hooks/nvim.lua) and calls
-- SpectraTheming.undo() when it is gone. Catppuccin (yours) gets these as
-- colour overrides, compiled to a temp dir so its cache is never touched;
-- any other colorscheme gives way to mini.base16 when it is installed.

local p = {
	base00 = "{{base00}}",
	base01 = "{{base01}}",
	base02 = "{{base02}}",
	base03 = "{{base03}}",
	base04 = "{{base04}}",
	base05 = "{{base05}}",
	base06 = "{{base06}}",
	base07 = "{{base07}}",
	base08 = "{{base08}}",
	base09 = "{{base09}}",
	base0A = "{{base0A}}",
	base0B = "{{base0B}}",
	base0C = "{{base0C}}",
	base0D = "{{base0D}}",
	base0E = "{{base0E}}",
	base0F = "{{base0F}}",
}

local S = _G.SpectraTheming or {}
_G.SpectraTheming = S

local function mix(a, b, t)
	local out = "#"
	for i = 2, 6, 2 do
		local x, y = tonumber(a:sub(i, i + 1), 16), tonumber(b:sub(i, i + 1), 16)
		out = out .. string.format("%02x", math.floor(x + (y - x) * t + 0.5))
	end
	return out
end

-- Catppuccin's names from the 16 (the base16 Catppuccin schemes' mapping).
local function catppuccin(flavour)
	local c = {
		base = p.base00,
		mantle = mix(p.base00, "#000000", 0.17),
		crust = mix(p.base00, "#000000", 0.33),
		surface0 = p.base01,
		surface1 = p.base02,
		surface2 = mix(p.base02, p.base03, 0.5),
		overlay0 = p.base03,
		overlay1 = mix(p.base03, p.base04, 0.33),
		overlay2 = mix(p.base03, p.base04, 0.66),
		subtext0 = p.base04,
		subtext1 = mix(p.base04, p.base05, 0.5),
		text = p.base05,
		rosewater = p.base06,
		lavender = p.base07,
		red = p.base08,
		maroon = mix(p.base08, p.base06, 0.3),
		peach = p.base09,
		yellow = p.base0A,
		green = p.base0B,
		teal = p.base0C,
		sky = mix(p.base0C, p.base0D, 0.3),
		sapphire = mix(p.base0C, p.base0D, 0.6),
		blue = p.base0D,
		mauve = p.base0E,
		pink = mix(p.base0E, p.base0F, 0.5),
		flamingo = p.base0F,
	}
	-- The flavour's own colours (Spectra's Catppuccin): keep it exact.
	local ok, own = pcall(require, "catppuccin.palettes." .. flavour)
	if ok then
		local same = true
		for _, k in ipairs({ "base", "surface0", "surface1", "overlay0", "subtext0", "text", "red", "blue" }) do
			same = same and own[k] and own[k]:lower() == c[k]
		end
		if same then
			return {}
		end
	end
	return c
end

-- Each undo runs once, so the next file starts again from your colours.
local cat_ok, cat = pcall(require, "catppuccin")
if S.cat or (cat_ok and (vim.g.colors_name or ""):find("^catppuccin")) then
	S.own = S.own or vim.g.colors_name
	S.cat = S.cat or vim.deepcopy(cat.options)
	local o = vim.deepcopy(S.cat)
	local flavour = cat.flavour or o.flavour or "mocha"
	o.compile_path = vim.fn.fnamemodify(vim.fn.tempname(), ":h") .. "/spectra-catppuccin"
	o.color_overrides = vim.tbl_deep_extend("force", o.color_overrides or {}, { [flavour] = catppuccin(flavour) })
	cat.options = o
	-- Catppuccin's compiler keeps the options it saw when first required:
	-- reload it around the compile so it writes to the temp dir, and so a
	-- later compile of yours sees your options again.
	package.loaded["catppuccin.lib.compiler"] = nil
	cat.compile()
	package.loaded["catppuccin.lib.compiler"] = nil
	vim.cmd.colorscheme(S.own)
	S.undo = function()
		local own, orig = S.own, S.cat
		S.undo, S.cat, S.own = nil, nil, nil
		cat.options = orig
		vim.cmd.colorscheme(own)
	end
	return
end

local mini_ok, base16 = pcall(require, "mini.base16")
if mini_ok then
	if not S.undo then
		S.own = vim.g.colors_name
	end
	base16.setup({ palette = p, use_cterm = true })
	vim.g.colors_name = "spectra"
	-- Plugins that follow colorschemes (lualine) repaint.
	vim.api.nvim_exec_autocmds("ColorScheme", { pattern = "spectra" })
	S.undo = function()
		local own = S.own
		S.undo, S.own = nil, nil
		vim.cmd("highlight clear")
		if own then
			pcall(vim.cmd.colorscheme, own)
		end
	end
end

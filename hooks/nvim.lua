-- Spectra theming: follow spectra-theming's nvim.lua; when it is gone,
-- SpectraTheming.undo() brings your colorscheme back. Event-driven: watches
-- the theming directory (or the nearest parent while it does not exist) and
-- re-arms after every event, so a deleted and recreated directory is followed.
-- The first check waits for the end of startup, after your colorscheme.
do
	local dir = (vim.env.XDG_STATE_HOME or (vim.env.HOME .. "/.local/state")) .. "/spectra/theming"
	local file = dir .. "/nvim.lua"
	local last
	local function check()
		local st = vim.uv.fs_stat(file)
		local key = st and table.concat({ st.ino, st.mtime.sec, st.mtime.nsec, st.size }, ":") or false
		if key == last then
			return
		end
		last = key
		if key then
			local ok, err = pcall(dofile, file)
			if not ok then
				vim.notify("Spectra theming: " .. tostring(err), vim.log.levels.WARN)
			end
		elseif _G.SpectraTheming and _G.SpectraTheming.undo then
			pcall(_G.SpectraTheming.undo)
		end
	end

	local watcher = vim.uv.new_fs_event()
	local debounce = vim.uv.new_timer()
	local arm
	local function changed()
		debounce:stop()
		debounce:start(100, 0, vim.schedule_wrap(function()
			check()
			arm()
		end))
	end
	arm = function()
		watcher:stop()
		local target = dir
		while not vim.uv.fs_stat(target) and target ~= "/" do
			target = vim.fs.dirname(target)
		end
		-- An error (the directory went) re-arms like any change.
		watcher:start(target, {}, changed)
	end
	vim.schedule(function()
		check()
		arm()
	end)
end

-- Manages the dedicated Google Chrome window used by the apply-careful and apply-quick skills.
--
-- Usage:
--   osascript .opencode/apply/scripts/chrome_window.applescript open <url>
--   osascript .opencode/apply/scripts/chrome_window.applescript activate <window-id>
--   osascript .opencode/apply/scripts/chrome_window.applescript close <window-id>
--
-- "open" prints the new Chrome window id.

on run argv
	if (count of argv) < 2 then
		return "ERROR: usage: chrome_window.applescript open <url> | activate <window-id> | close <window-id>"
	end if
	set actionName to item 1 of argv
	set targetValue to item 2 of argv

	if actionName is "open" then
		tell application "Google Chrome"
			activate
			set w to make new window
			set wid to id of w
			set URL of active tab of w to targetValue
			return wid as text
		end tell
	else if actionName is "activate" then
		try
			set winNumber to targetValue as integer
			tell application "Google Chrome"
				activate
				set w to window id winNumber
				set index of w to 1
				set active tab index of w to 1
			end tell
			return "OK"
		on error errMsg number errNum
			return "ERROR: " & errMsg & " (" & errNum & ")"
		end try
	else if actionName is "close" then
		try
			set winNumber to targetValue as integer
			tell application "Google Chrome"
				close (window id winNumber)
			end tell
			return "OK"
		on error errMsg number errNum
			return "ERROR: " & errMsg & " (" & errNum & ")"
		end try
	else
		return "ERROR: unknown action " & actionName
	end if
end run

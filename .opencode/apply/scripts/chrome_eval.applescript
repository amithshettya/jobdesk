-- Runs JavaScript inside Google Chrome for the apply-careful and apply-quick skills.
--
-- Usage:
--   osascript .opencode/apply/scripts/chrome_eval.applescript <js-file> [window-id-or-url-substring] [arg]
--
-- <js-file>                 Path to a JS file. Relative paths resolve against caller cwd.
-- [window-id-or-url-substring]
--                           Chrome window id returned by chrome_window.applescript, or a
--                           URL substring. Omitted uses the active tab of the front window.
-- [arg]                     Optional. Replaces literal token __CHROME_EVAL_ARG__ in the JS
--                           in memory before execution, so secrets are not written to disk.
--
-- Prints the JS result as text, or a line starting with "ERROR:" on failure.

on run argv
	if (count of argv) < 1 then
		return "ERROR: usage: chrome_eval.applescript <js-file> [window-id-or-url-substring] [arg]"
	end if

	set jsPath to item 1 of argv
	set target to ""
	set extraArg to ""
	set hasExtraArg to false
	if (count of argv) >= 2 then set target to item 2 of argv
	if (count of argv) >= 3 then
		set extraArg to item 3 of argv
		set hasExtraArg to true
	end if

	if jsPath does not start with "/" then
		set cwd to do shell script "pwd"
		if cwd ends with "/" then
			set jsPath to cwd & jsPath
		else
			set jsPath to cwd & "/" & jsPath
		end if
	end if

	try
		set jsFile to POSIX file jsPath
		set jsCode to read jsFile as «class utf8»
	on error errMsg number errNum
		return "ERROR: cannot read JS file " & jsPath & ": " & errMsg & " (" & errNum & ")"
	end try

	if hasExtraArg then set jsCode to my replaceText(jsCode, "__CHROME_EVAL_ARG__", extraArg)

	tell application "Google Chrome"
		if target is "" then
			if (count of windows) is 0 then return "ERROR: no Chrome window is open"
			try
				set res to execute active tab of front window javascript jsCode
				return my stringify(res)
			on error errMsg number errNum
				return "ERROR: " & errMsg & " (" & errNum & ")"
			end try
		end if

		set usedWindowId to false
		try
			set winNumber to target as integer
			set w to window id winNumber
			set usedWindowId to true
		end try
		if usedWindowId then
			try
				set res to execute active tab of w javascript jsCode
				return my stringify(res)
			on error errMsg number errNum
				return "ERROR: " & errMsg & " (" & errNum & ")"
			end try
		end if

		set winCount to count of windows
		repeat with wi from 1 to winCount
			set tabCount to count of tabs of window wi
			repeat with ti from 1 to tabCount
				set tabUrl to ""
				try
					set tabUrl to URL of tab ti of window wi
				end try
				if tabUrl contains target then
					try
						set res to execute tab ti of window wi javascript jsCode
						return my stringify(res)
					on error errMsg number errNum
						return "ERROR: " & errMsg & " (" & errNum & ")"
					end try
				end if
			end repeat
		end repeat
		return "ERROR: no Chrome window id or tab URL contains '" & target & "'"
	end tell
end run

on stringify(value)
	if value is missing value then return "undefined"
	try
		return value as text
	on error
		return "ERROR: could not convert JS result to text"
	end try
end stringify

on replaceText(theText, searchString, replaceString)
	set oldTID to AppleScript's text item delimiters
	set AppleScript's text item delimiters to searchString
	set parts to text items of theText
	set AppleScript's text item delimiters to replaceString
	set replaced to parts as text
	set AppleScript's text item delimiters to oldTID
	return replaced
end replaceText

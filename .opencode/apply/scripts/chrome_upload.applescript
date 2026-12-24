-- Uploads a local file into a file input through Chrome's native file picker.
--
-- Usage:
--   osascript .opencode/apply/scripts/chrome_upload.applescript <window-id> <css-selector> <file-path>
--
-- <css-selector> selects the input[type=file] in the top page. If a programmatic
-- click does not open the picker, the helper focuses a nearby visible Attach/Upload
-- button and activates it with a trusted Space key event.
--
-- Prints "OK: <filename>" after the page shows the attached file, or "ERROR: ...".
-- On failure, the file picker is dismissed.

on run argv
	if (count of argv) < 3 then
		return "ERROR: usage: chrome_upload.applescript <window-id> <css-selector> <file-path>"
	end if
	set winId to (item 1 of argv) as integer
	set selector to item 2 of argv
	set filePath to item 3 of argv

	try
		do shell script "test -f " & quoted form of filePath
	on error
		return "ERROR: file not found: " & filePath
	end try

	set fileName to do shell script "basename " & quoted form of filePath
	try
		tell application "Google Chrome"
			activate
			set w to window id winId
			set index of w to 1
			set active tab index of w to 1
		end tell
	on error errMsg number errNum
		return "ERROR: cannot focus Chrome window " & winId & ": " & errMsg & " (" & errNum & ")"
	end try
	delay 0.25

	set escapedSelector to my jsQuote(selector)
	set clickJs to "(()=>{const el=document.querySelector(" & escapedSelector & "); if(!el) return 'MISSING'; if(el.tagName!=='INPUT'||el.type!=='file') return 'NOT_FILE'; el.scrollIntoView({block:'center'}); el.click(); return 'CLICKED';})()"
	set clickResult to ""
	try
		tell application "Google Chrome"
			set clickResult to execute active tab of window id winId javascript clickJs
		end tell
	on error errMsg number errNum
		return "ERROR: cannot click file input: " & errMsg & " (" & errNum & ")"
	end try
	if clickResult is not "CLICKED" then return "ERROR: file input " & selector & " returned " & clickResult

	set sheetOpened to my waitForSheet(12)
	if not sheetOpened then
		-- Programmatic file input clicks can be rejected without user activation.
		-- Focus a visible Attach/Upload button near the input and press Space.
		set focusJs to "(()=>{const el=document.querySelector(" & escapedSelector & "); if(!el) return 'MISSING'; let root=el.parentElement; for(let i=0;i<5&&root;i++){const btn=Array.from(root.querySelectorAll('button,label')).find(b=>{const s=getComputedStyle(b);const t=(b.innerText||b.textContent||'').trim();return s.display!=='none'&&s.visibility!=='hidden'&&t&&!/dropbox/i.test(t)&&/attach|upload|choose|browse|select file|add file/i.test(t);}); if(btn){btn.scrollIntoView({block:'center'}); btn.focus(); return 'FOCUSED:'+((btn.innerText||btn.textContent||'').trim());} root=root.parentElement;} const global=Array.from(document.querySelectorAll('button')).find(b=>{const t=(b.innerText||b.textContent||'').trim();return t&&!/dropbox/i.test(t)&&/^attach$|^upload$|^choose file$|^browse$/i.test(t);}); if(global){global.scrollIntoView({block:'center'}); global.focus(); return 'FOCUSED:'+((global.innerText||global.textContent||'').trim());} return 'NO_TRIGGER';})()"
		set focusResult to ""
		try
			tell application "Google Chrome"
				set focusResult to execute active tab of window id winId javascript focusJs
			end tell
		end try
		if focusResult does not start with "FOCUSED:" then return "ERROR: file picker did not open and no Attach/Upload button found (" & focusResult & ")"
		tell application "System Events"
			key code 49
		end tell
		set sheetOpened to my waitForSheet(24)
	end if
	if not sheetOpened then return "ERROR: file picker did not open"

	tell application "System Events"
		keystroke "g" using {command down, shift down}
		delay 1.0
		keystroke filePath
		delay 0.8
		key code 36
		delay 1.2
		key code 36
	end tell

	set verifyJs to "(()=>{const name=" & my jsQuote(fileName) & "; const inputs=Array.from(document.querySelectorAll('input[type=file]')); const hasInput=inputs.some(el=>el.files&&Array.from(el.files).some(f=>f.name===name)); const body=(document.body.innerText||''); const hasText=body.toLowerCase().includes(name.toLowerCase()); return (hasInput||hasText) ? 'ATTACHED' : '';})()"
	set attached to false
	repeat 60 times
		delay 0.5
		try
			tell application "Google Chrome"
				set attachedResult to execute active tab of window id winId javascript verifyJs
			end tell
			if attachedResult is "ATTACHED" then
				set attached to true
				exit repeat
			end if
		end try
	end repeat
	if attached then return "OK: " & fileName

	try
		tell application "System Events" to key code 53
	end try
	return "ERROR: upload did not attach " & filePath
end run

on waitForSheet(maxTries)
	repeat maxTries times
		delay 0.25
		try
			tell application "System Events"
				if (count of sheets of window 1 of process "Google Chrome") > 0 then return true
			end tell
		end try
	end repeat
	return false
end waitForSheet

on jsQuote(s)
	set s to my replaceAll(s, "\\", "\\\\")
	set s to my replaceAll(s, "'", "\\'")

	set s to my replaceAll(s, linefeed, "\\n")
	set s to my replaceAll(s, return, "\\r")
	return "'" & s & "'"
end jsQuote

on replaceAll(sourceText, oldText, newText)
	set oldTID to AppleScript's text item delimiters
	set AppleScript's text item delimiters to oldText
	set parts to text items of sourceText
	set AppleScript's text item delimiters to newText
	set joinedText to parts as text
	set AppleScript's text item delimiters to oldTID
	return joinedText
end replaceAll

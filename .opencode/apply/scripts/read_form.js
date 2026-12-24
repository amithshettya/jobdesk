// Generic page and form reader for job application pages.
// Run inside a Chrome tab via .opencode/apply/scripts/chrome_eval.applescript.
// Returns JSON describing visible fields, labels, required flags, values, options,
// checkbox state, file inputs, file-upload blocks, buttons, errors, iframes, and text.
(function () {
  'use strict';

  var MAX_TEXT = 600;

  function clean(text) {
    return String(text == null ? '' : text).replace(/\s+/g, ' ').trim();
  }

  function clip(text, max) {
    var value = clean(text);
    if (value.length > max) return value.slice(0, max) + '...';
    return value;
  }

  function textOf(el) {
    if (!el) return '';
    return clean(el.innerText || el.textContent || '');
  }

  function isDisplayed(el) {
    if (!el || !el.getClientRects || el.getClientRects().length === 0) return false;
    var style = window.getComputedStyle(el);
    if (style.display === 'none' || style.visibility === 'hidden' || style.visibility === 'collapse') return false;
    return true;
  }

  function isControlUsable(el) {
    // Checkboxes and radios are often opacity-0 inputs wrapped by a visible label.
    if (el.type === 'checkbox' || el.type === 'radio') {
      if (isDisplayed(el)) return true;
      var wrapping = el.closest ? el.closest('label') : null;
      return !!(wrapping && isDisplayed(wrapping));
    }
    return isDisplayed(el);
  }

  function cssEscape(value) {
    if (window.CSS && typeof window.CSS.escape === 'function') return window.CSS.escape(value);
    return String(value).replace(/["\\\]]/g, '\\$&');
  }

  function textFromIds(ids) {
    if (!ids) return '';
    return clean(String(ids).split(/\s+/).map(function (id) {
      var node = document.getElementById(id);
      return node ? textOf(node) : '';
    }).join(' '));
  }

  function labelNodesFor(el) {
    var nodes = [];
    if (!el || !el.getAttribute) return nodes;
    var labelledBy = el.getAttribute('aria-labelledby');
    if (labelledBy) {
      String(labelledBy).split(/\s+/).forEach(function (id) {
        var node = document.getElementById(id);
        if (node && nodes.indexOf(node) === -1) nodes.push(node);
      });
    }
    if (el.id) {
      var fors = document.querySelectorAll('label[for="' + cssEscape(el.id) + '"]');
      for (var i = 0; i < fors.length; i++) {
        if (nodes.indexOf(fors[i]) === -1) nodes.push(fors[i]);
      }
    }
    var wrapping = el.closest ? el.closest('label') : null;
    if (wrapping && nodes.indexOf(wrapping) === -1) nodes.push(wrapping);
    return nodes;
  }

  function directLabelText(el) {
    if (!el || !el.getAttribute) return '';
    var ariaLabel = el.getAttribute('aria-label');
    if (ariaLabel && clean(ariaLabel)) return clean(ariaLabel);
    var nodes = labelNodesFor(el);
    return clean(nodes.map(textOf).join(' '));
  }

  function fieldContainer(el) {
    if (!el || !el.closest) return null;
    return el.closest('[data-field], fieldset, .application-question, [class*="question"], .field, .form-group, [class*="form-field"], [class*="field-wrapper"]');
  }

  function questionLabelNodes(el) {
    var container = fieldContainer(el);
    var out = [];
    if (!container) return out;
    var nodes = container.querySelectorAll('label, legend, .label, [class*="label"]');
    for (var i = 0; i < nodes.length && out.length < 3; i++) {
      var node = nodes[i];
      if (node.contains(el)) continue;
      if (node.closest('.select__menu, .select__options, [role="listbox"], [role="menu"], .select__option')) continue;
      if (!textOf(node)) continue;
      out.push(node);
    }
    return out;
  }

  function rawLabelWithContainer(el) {
    var direct = directLabelText(el);
    if (direct) return direct;
    var container = fieldContainer(el);
    if (!container) return '';
    var ariaLabel = container.getAttribute('aria-label');
    if (ariaLabel && clean(ariaLabel)) return clean(ariaLabel);
    var labelledBy = container.getAttribute('aria-labelledby');
    if (labelledBy) {
      var fromIds = textFromIds(labelledBy);
      if (fromIds) return fromIds;
    }
    if (container.id) {
      var fors = document.querySelectorAll('label[for="' + cssEscape(container.id) + '"]');
      if (fors.length && textOf(fors[0])) return textOf(fors[0]);
    }
    var candidates = questionLabelNodes(el);
    if (candidates.length) return textOf(candidates[0]);
    return '';
  }

  function cleanLabel(raw) {
    return clip(String(raw || '').replace(/\*/g, ' '), 300);
  }

  function isRequired(el, rawLabel) {
    if (!el) return false;
    if (el.required) return true;
    if (el.getAttribute && el.getAttribute('aria-required') === 'true') return true;
    if (rawLabel && String(rawLabel).indexOf('*') !== -1) return true;
    var directNodes = labelNodesFor(el);
    for (var i = 0; i < directNodes.length; i++) {
      var node = directNodes[i];
      if (node.classList && (node.classList.contains('required') || node.classList.contains('is-required'))) return true;
      if (node.querySelector && node.querySelector('.required')) return true;
    }
    var qNodes = questionLabelNodes(el);
    for (var j = 0; j < qNodes.length; j++) {
      var q = qNodes[j];
      if (textOf(q).indexOf('*') !== -1) return true;
      if (q.classList && (q.classList.contains('required') || q.classList.contains('is-required'))) return true;
      if (q.querySelector && q.querySelector('.required, [class*="required"]')) return true;
    }
    var container = fieldContainer(el);
    if (container && container.getAttribute('data-required') === 'true') return true;
    return false;
  }

  function helpText(el) {
    if (!el || !el.getAttribute) return '';
    var describedBy = el.getAttribute('aria-describedby');
    var text = describedBy ? textFromIds(describedBy) : '';
    if (el.getAttribute('placeholder')) return clip(el.getAttribute('placeholder'), 200);
    return clip(text, 300);
  }

  function baseField(el) {
    var raw = rawLabelWithContainer(el);
    var qNodes = questionLabelNodes(el);
    return {
      id: el.id || '',
      name: el.getAttribute('name') || '',
      label: cleanLabel(raw),
      question: qNodes.length ? cleanLabel(textOf(qNodes[0])) : cleanLabel(raw),
      required: isRequired(el, raw),
      disabled: !!el.disabled || el.getAttribute('aria-disabled') === 'true',
      hint: helpText(el)
    };
  }

  // ---------------------------------------------------------------- inputs
  var inputs = [];
  var checkboxes = [];
  var radios = [];
  var radioGroups = {};
  var fileInputs = [];

  var inputNodes = document.querySelectorAll('input');
  for (var i = 0; i < inputNodes.length; i++) {
    var input = inputNodes[i];
    var type = (input.getAttribute('type') || 'text').toLowerCase();
    if (['hidden', 'submit', 'button', 'reset', 'image'].indexOf(type) !== -1) continue;
    // Combobox inputs are reported once in the comboboxes section.
    if (input.getAttribute('role') === 'combobox' || (input.closest && input.closest('.select__control'))) continue;
    if (!isControlUsable(input)) continue;

    if (type === 'checkbox') {
      var cbField = baseField(input);
      cbField.value = !!input.checked;
      cbField.checked = !!input.checked;
      checkboxes.push(cbField);
      continue;
    }
    if (type === 'radio') {
      var rField = baseField(input);
      rField.checked = !!input.checked;
      rField.value = input.value;
      var groupKey = rField.name || rField.label || ('radio-' + radios.length);
      radios.push(rField);
      if (!radioGroups[groupKey]) radioGroups[groupKey] = [];
      radioGroups[groupKey].push(rField);
      continue;
    }
    if (type === 'file') {
      var fField = baseField(input);
      fField.accept = input.getAttribute('accept') || '';
      fField.multiple = !!input.multiple;
      fField.files = [];
      if (input.files) {
        for (var fi = 0; fi < input.files.length; fi++) fField.files.push(input.files[fi].name);
      }
      fileInputs.push(fField);
      continue;
    }

    var field = baseField(input);
    field.type = type;
    field.value = input.value;
    field.autocomplete = input.getAttribute('autocomplete') || '';
    field.readonly = !!input.readOnly;
    inputs.push(field);
  }

  // --------------------------------------------------------------- selects
  var selects = [];
  var selectNodes = document.querySelectorAll('select');
  for (var si = 0; si < selectNodes.length; si++) {
    var sel = selectNodes[si];
    if (!isControlUsable(sel)) continue;
    var sField = baseField(sel);
    sField.value = sel.value;
    var selectedTexts = [];
    sField.options = [];
    for (var oi = 0; oi < sel.options.length; oi++) {
      var opt = sel.options[oi];
      var optText = clean(opt.textContent || opt.label || '');
      sField.options.push({ value: opt.value, text: clip(optText, 160), disabled: !!opt.disabled });
      if (opt.selected) selectedTexts.push(optText);
    }
    sField.selectedText = clip(selectedTexts.join(', '), 300);
    sField.multiple = !!sel.multiple;
    selects.push(sField);
  }

  // ------------------------------------------------------------- textareas
  var textareas = [];
  var textareaNodes = document.querySelectorAll('textarea');
  for (var ti = 0; ti < textareaNodes.length; ti++) {
    var ta = textareaNodes[ti];
    if (!isControlUsable(ta)) continue;
    var tField = baseField(ta);
    tField.value = ta.value;
    tField.readonly = !!ta.readOnly;
    textareas.push(tField);
  }

  // ------------------------------------------------------------ comboboxes
  var comboboxes = [];
  var seenWidgets = [];

  function comboboxFrom(anchor, inputEl) {
    if (!anchor || seenWidgets.indexOf(anchor) !== -1) return;
    seenWidgets.push(anchor);
    var probe = inputEl || anchor;
    var raw = rawLabelWithContainer(probe) || rawLabelWithContainer(anchor);
    var cField = {
      id: (inputEl && inputEl.id) || anchor.id || '',
      name: (inputEl && inputEl.getAttribute('name')) || anchor.getAttribute('name') || '',
      label: cleanLabel(raw),
      required: isRequired(probe, raw) || isRequired(anchor, raw),
      disabled: !!((inputEl && inputEl.disabled) || anchor.classList.contains('select__control--is-disabled') || anchor.getAttribute('aria-disabled') === 'true'),
      isReactSelect: anchor.classList.contains('select__control'),
      isMulti: anchor.classList.contains('select__control--is-multi') || !!anchor.querySelector('.select__multi-value') || (inputEl && inputEl.getAttribute('aria-multiselectable') === 'true'),
      expanded: (inputEl && inputEl.getAttribute('aria-expanded') === 'true') || anchor.getAttribute('aria-expanded') === 'true',
      value: '',
      isPlaceholder: false,
      options: []
    };

    if (cField.isReactSelect || anchor.classList.contains('select-shell')) {
      var single = anchor.querySelector('.select__single-value');
      var multi = anchor.querySelectorAll('.select__multi-value__label, .select__multi-value__text');
      var placeholder = anchor.querySelector('.select__placeholder');
      if (multi.length) {
        cField.value = clip(Array.prototype.map.call(multi, textOf).join(', '), 400);
      } else if (single) {
        cField.value = clip(textOf(single), 400);
      } else if (placeholder) {
        cField.value = clip(textOf(placeholder), 400);
        cField.isPlaceholder = true;
      }
      var opts = anchor.querySelectorAll('.select__option, [role="option"]');
      for (var ci = 0; ci < opts.length && ci < 200; ci++) {
        var optNode = opts[ci];
        var optTxt = clean(textOf(optNode));
        if (!optTxt) continue;
        if (cField.options.indexOf(optTxt) === -1) cField.options.push(clip(optTxt, 200));
      }
    } else {
      cField.value = inputEl ? inputEl.value : clip(textOf(anchor), 300);
      if (inputEl && inputEl.value && inputEl.value === (inputEl.getAttribute('placeholder') || '')) {
        cField.isPlaceholder = true;
      }
      var listId = inputEl && inputEl.getAttribute('aria-controls');
      if (listId) {
        var list = document.getElementById(listId);
        if (list) {
          var listOpts = list.querySelectorAll('[role="option"], option, li');
          for (var li = 0; li < listOpts.length && li < 200; li++) {
            var lt = clean(textOf(listOpts[li]));
            if (lt && cField.options.indexOf(lt) === -1) cField.options.push(clip(lt, 200));
          }
        }
      }
    }
    comboboxes.push(cField);
  }

  var comboNodes = document.querySelectorAll('[role="combobox"], .select__control');
  for (var comboIndex = 0; comboIndex < comboNodes.length; comboIndex++) {
    var comboNode = comboNodes[comboIndex];
    if (!isControlUsable(comboNode)) continue;
    var control = comboNode.closest ? comboNode.closest('.select__control') : null;
    var anchor = control || comboNode;
    var inputEl = comboNode.tagName === 'INPUT' ? comboNode : (anchor.querySelector('input[role="combobox"], input') || null);
    if (!inputEl && anchor.matches && anchor.matches('[role="combobox"]')) inputEl = anchor;
    comboboxFrom(anchor, inputEl);
  }
  // Some react-select shells expose only the wrapper and the value container.
  var shellNodes = document.querySelectorAll('.select-shell');
  for (var sh = 0; sh < shellNodes.length; sh++) {
    var shell = shellNodes[sh];
    if (!isDisplayed(shell)) continue;
    var shellControl = shell.querySelector('.select__control');
    if (shellControl) continue;
    if (seenWidgets.some(function (w) { return shell.contains(w) || w.contains(shell); })) continue;
    var shellInput = shell.querySelector('input');
    if (shellInput) comboboxFrom(shell, shellInput);
  }

  // ----------------------------------------------------------- file blocks
  var fileUploadBlocks = [];
  var blockSelectors = '[class*="file-upload"], [class*="fileUpload"], [class*="upload-block"], [class*="uploadBlock"], .dropzone, [data-testid*="upload"], [class*="dropzone"], [class*="attach"], [class*="attachment"]';
  var blockNodes = document.querySelectorAll(blockSelectors);
  var seenBlockText = [];
  for (var bi = 0; bi < blockNodes.length; bi++) {
    var block = blockNodes[bi];
    if (!isDisplayed(block)) continue;
    var blockText = clip(textOf(block), 300);
    if (!blockText) continue;
    if (seenBlockText.indexOf(blockText) !== -1) continue;
    seenBlockText.push(blockText);
    fileUploadBlocks.push({
      tag: block.tagName.toLowerCase(),
      id: block.id || '',
      className: clip(String(block.className || ''), 120),
      text: blockText
    });
    if (fileUploadBlocks.length >= 30) break;
  }

  // --------------------------------------------------------------- buttons
  var buttons = [];
  var buttonNodes = document.querySelectorAll('button, input[type="submit"], input[type="button"], [role="button"]');
  var seenButtons = [];
  for (var bti = 0; bti < buttonNodes.length; bti++) {
    var btn = buttonNodes[bti];
    if (!isDisplayed(btn)) continue;
    if (btn.closest('.select__control, .select__menu, [role="listbox"]')) continue;
    var btnText = clean(btn.innerText || btn.textContent || btn.value || btn.getAttribute('aria-label') || '');
    btnText = clip(btnText, 120);
    if (!btnText) continue;
    var btnType = (btn.getAttribute('type') || '').toLowerCase();
    var key = btnText + '|' + btnType + '|' + (btn.id || '');
    if (seenButtons.indexOf(key) !== -1) continue;
    seenButtons.push(key);
    buttons.push({
      text: btnText,
      type: btnType,
      id: btn.id || '',
      name: btn.getAttribute('name') || '',
      disabled: !!btn.disabled || btn.getAttribute('aria-disabled') === 'true',
      className: clip(String(btn.className || ''), 100)
    });
    if (buttons.length >= 80) break;
  }

  // ---------------------------------------------------------------- errors
  var errors = [];
  function pushError(text) {
    var value = clip(text, 400);
    if (!value) return;
    if (errors.indexOf(value) === -1) errors.push(value);
  }

  var errorSelectors = '[role="alert"], .error, .errors, .field-error, [class*="error-message"], [class*="errorMessage"], [class*="field_error"], [class*="invalid-feedback"], .application-error, [data-testid*="error"]';
  var errorNodes = document.querySelectorAll(errorSelectors);
  for (var ei = 0; ei < errorNodes.length && errors.length < 40; ei++) {
    var errNode = errorNodes[ei];
    if (!isDisplayed(errNode)) continue;
    if (errNode.closest('.select__control, .select__menu, [role="listbox"]')) continue;
    pushError(textOf(errNode));
  }
  var invalidNodes = document.querySelectorAll('[aria-invalid="true"]');
  for (var ii = 0; ii < invalidNodes.length && errors.length < 40; ii++) {
    var inv = invalidNodes[ii];
    if (!isVisibleControl(inv)) continue;
    var rawInv = rawLabelWithContainer(inv);
    var described = inv.getAttribute('aria-describedby') ? textFromIds(inv.getAttribute('aria-describedby')) : '';
    pushError('invalid field: ' + cleanLabel(rawInv) + (described ? ' - ' + described : ''));
  }

  function isVisibleControl(el) {
    if (!el) return false;
    if (isDisplayed(el)) return true;
    var lab = el.closest ? el.closest('label') : null;
    return !!(lab && isDisplayed(lab));
  }

  var iframes = [];
  var frameNodes = document.querySelectorAll('iframe');
  for (var fi2 = 0; fi2 < frameNodes.length; fi2++) {
    var frame = frameNodes[fi2];
    var frameSrc = frame.getAttribute('src') || '';
    if (!frameSrc) continue;
    iframes.push({ src: frameSrc, id: frame.id || '', name: frame.getAttribute('name') || '' });
    if (iframes.length >= 30) break;
  }

  var output = {
    title: document.title,
    url: location.href,
    body_snippet: clip(textOf(document.body), 4000),
    iframes: iframes,
    inputs: inputs,
    selects: selects,
    textareas: textareas,
    comboboxes: comboboxes,
    checkboxes: checkboxes,
    radios: radios,
    file_inputs: fileInputs,
    file_upload_blocks: fileUploadBlocks,
    buttons: buttons,
    errors: errors
  };

  return JSON.stringify(output, null, 2);
})();

//! Built-in directory index, in the spirit of pad.js: a self-contained page
//! with inline CSS/JS, file metadata, sorting, and optional uploads.
//!
//! Rendering is allocation-free. The whole page is built in a caller-provided
//! `FixedBuf`; if a directory is too large the listing is truncated cleanly.

use crate::fixedbuf::FixedBuf;
use crate::mime;
use crate::path::MAX_PATH;
use crate::platform::{DirEntry, EntryKind};

pub(crate) const CSS: &[u8] = br###"
:root { color-scheme: light dark; }
* { box-sizing: border-box; }
body {
  margin: 0; background: #f5f6f8;
  font: 14px/1.55 ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
}
body, .here, .crumb a, td.name a { color: #17191d; }
a, .brand, .note code, footer a, tr.parent td.name a { color: #0b63b6; }
main { max-width: 1100px; margin: 0 auto; padding: 16px 16px 48px; }
header {
  max-width: 1100px; margin: 0 auto; padding: 14px 16px 0;
}
.brand { display: inline-block; font-weight: 700; text-decoration: none; letter-spacing: .02em; margin-right: .85em; }
.crumb { display: inline; overflow-wrap: anywhere; word-wrap: break-word; }
.crumb a { text-decoration: none; }
.crumb a:hover { color: #0b63b6; text-decoration: underline; }
.sep { padding: 0 .1em; }
h1 { font-size: 15px; font-weight: 600; margin: .2em 0 1em; overflow-wrap: anywhere; word-wrap: break-word; }
h1 .path { font-weight: 400; }
.tools { margin: 0 0 .9em; }
.tools .btn, .tools label, .tools #status, .tools textarea { margin: 0 .55em .55em 0; }
.btn {
  display: inline-block; vertical-align: middle; cursor: pointer;
  border: 1px solid #d9dde4; background: #ffffff; color: #17191d;
  border-radius: 6px; padding: 6px 10px; font: inherit;
}
.btn:hover { background: #eef3f9; border-color: #0b63b6; }
.btn.primary { border-color: #0b63b6; color: #0b63b6; }
.btn input[type=file] { max-width: 180px; font: inherit; color: #5f6672; margin-left: .4em; }
#status { display: inline-block; vertical-align: middle; overflow-wrap: anywhere; word-wrap: break-word; }
#status:empty { display: none; }
#drop {
  display: none; border: 1px dashed #d9dde4; border-radius: 8px;
  padding: 13px 16px; margin: 0 0 1em; color: #5f6672; text-align: center;
}
#drop.over { border-color: #0b63b6; background: #eef3f9; color: #0b63b6; }
.js-only { display: none; }
.note { margin: 0 0 1em; }
table { width: 100%; border-collapse: collapse; background: #ffffff; border: 1px solid #d9dde4; border-radius: 8px; overflow: hidden; }
th, td { text-align: left; padding: 7px 10px; border-bottom: 1px solid #d9dde4; vertical-align: top; }
tr:last-child td { border-bottom: 0; }
th { font-weight: 500; white-space: nowrap; }
th button { background: none; border: 0; color: inherit; font: inherit; cursor: pointer; padding: 0; }
th button:hover { color: #0b63b6; text-decoration: underline; }
tbody tr:hover { background: #eef3f9; }
td.name { overflow-wrap: anywhere; word-wrap: break-word; }
td.name a { text-decoration: none; }
td.name a:hover { color: #0b63b6; text-decoration: underline; }
td.size, td.type { white-space: nowrap; }
td.size { text-align: right; font-variant-numeric: tabular-nums; }
td.modified { white-space: nowrap; }
tr.empty td { text-align: center; padding: 20px; }
footer { margin-top: 20px; font-size: .92em; padding: 0 16px; }
details { margin-top: 1em; padding: 0 16px; }
summary { cursor: pointer; }
pre { background: #ffffff; border: 1px solid #d9dde4; border-radius: 6px; padding: 10px 12px; overflow-x: auto; }
.crumb, .sep, #status, .note, th, td.size, td.type, td.modified, tr.empty td, footer, summary, h1 .path, td.name .symlink { color: #5f6672; }
#text-dialog {
  position: fixed; top: 0; right: 0; bottom: 0; left: 0; z-index: 20; display: none;
  background: #555555; background: rgba(23, 25, 29, .48); padding: 16px;
}
.dialog-panel {
  max-width: 600px; margin: 28px auto; background: #ffffff;
  border: 1px solid #d9dde4; border-radius: 8px; padding: 16px;
}
.dialog-panel h2 { font-size: 14px; margin: 0 0 .7em; }
.dialog-panel label { display: block; margin: 0 0 .6em; color: #5f6672; }
#classic-text textarea { display: block; margin-top: .45em; }
#classic-text textarea {
  width: 100%; min-height: 56px; resize: vertical; font: inherit;
  border: 1px solid #d9dde4; border-radius: 6px; padding: 6px 8px;
}
#text-name { width: 100%; }
#text-body {
  width: 100%; min-height: 140px; resize: vertical; font: inherit;
  border: 1px solid #d9dde4; border-radius: 6px; padding: 8px 10px;
  background: #ffffff; color: #17191d;
}
.dialog-actions { text-align: right; margin-top: .8em; }
.dialog-actions .btn { margin-left: .5em; }
@media (max-width: 760px) {
  th:nth-child(2), td:nth-child(2), th:nth-child(4), td:nth-child(4) { display: none; }
  th, td { padding: 6px 7px; }
  .btn input[type=file] { max-width: 130px; }
}
@media (prefers-color-scheme: dark) {
  body { background: #101216; }
  body, .btn, .crumb a, .here, td.name a { color: #e7eaf0; }
  a, .brand, .crumb a:hover, .note code, th button:hover, td.name a:hover, tr.parent td.name a, footer a, .btn.primary, #drop.over { color: #7bb8ff; }
  .crumb, .sep, h1 .path, .btn input[type=file], #status, #drop, .note, th, td.size, td.type, td.modified, td.name .symlink, tr.empty td, footer, summary { color: #9aa3b2; }
  .btn, #drop, table, th, td, pre { border-color: #272c35; }
  .btn, table, pre { background: #171a20; }
  .btn:hover, tbody tr:hover, #drop.over { background: #1d232d; }
  .btn:hover, .btn.primary, #drop.over { border-color: #7bb8ff; }
  #text-dialog { background: rgba(0, 0, 0, .62); }
  .dialog-panel { background: #171a20; border-color: #272c35; }
  .dialog-panel label { color: #9aa3b2; }
  #text-name, #text-body { background: #101216; border-color: #272c35; color: #e7eaf0; }
}
"###;

pub(crate) const JS: &[u8] = br###"
(function () {
  'use strict';
  var body = document.body;
  if (!body) return;

  function byId(id) { return document.getElementById(id); }
  function attr(el, name) { return el && el.getAttribute ? el.getAttribute(name) : null; }
  function setText(el, text) {
    if (!el) return;
    if (typeof el.textContent !== 'undefined') el.textContent = text;
    else el.innerText = text;
  }
  function setStatus(text) {
    setText(byId('status'), text);
  }
  function addEvent(el, type, fn) {
    if (!el) return;
    if (el.addEventListener) el.addEventListener(type, fn, false);
    else if (el.attachEvent) el.attachEvent('on' + type, fn);
  }
  function each(list, fn) {
    if (!list) return;
    for (var i = 0; i < list.length; i++) fn(list[i]);
  }
  function eachTag(tag, fn) { each(document.getElementsByTagName(tag), fn); }
  function hasClass(el, name) {
    return !!(el && el.className && (' ' + el.className + ' ').indexOf(' ' + name + ' ') !== -1);
  }
  function addClass(el, name) {
    if (el && !hasClass(el, name)) el.className = (el.className ? el.className + ' ' : '') + name;
  }
  function removeClass(el, name) {
    if (!el || !el.className) return;
    el.className = (' ' + el.className + ' ').replace(' ' + name + ' ', ' ').replace(/^\s+|\s+$/g, '');
  }
  function reveal(el, display) {
    if (!el) return;
    removeClass(el, 'js-only');
    el.style.display = display || '';
  }
  function createXhr() {
    if (window.XMLHttpRequest) {
      try { return new XMLHttpRequest(); } catch (e) {}
    }
    if (window.ActiveXObject) {
      try { return new ActiveXObject('Microsoft.XMLHTTP'); } catch (e) {}
    }
    return null;
  }

  var path = attr(body, 'data-path') || window.location.pathname;
  if (path.charAt(path.length - 1) !== '/') path += '/';
  var canUpload = attr(body, 'data-upload') === '1';

  function putFileAt(file, relative, done, fail) {
    var xhr = createXhr();
    if (!xhr) { fail('XMLHttpRequest is not available'); return; }
    try { xhr.open('PUT', path + relative); }
    catch (e) { fail('Cannot start upload'); return; }
    if (xhr.upload && xhr.upload.onprogress) {
      xhr.upload.onprogress = function (event) {
        if (event.lengthComputable) {
          setStatus(file.name + ': ' + Math.round(event.loaded * 100 / event.total) + '%');
        }
      };
    }
    xhr.onreadystatechange = function () {
      if (xhr.readyState !== 4) return;
      if (xhr.status >= 200 && xhr.status < 300) { done(); return; }
      var text = '';
      try { text = xhr.responseText || ''; } catch (e) {}
      fail(file.name + ': ' + xhr.status + ' ' + text);
    };
    try { xhr.send(file); }
    catch (e) { fail(file.name + ': cannot send file'); }
  }

  function putFile(file, done, fail) {
    putFileAt(file, encodeURIComponent(file.name), done, fail);
  }

  function mkdirRequest(relative, done, fail) {
    var xhr = createXhr();
    if (!xhr) { fail('XMLHttpRequest is not available'); return; }
    try { xhr.open('PUT', path + relative + '/'); }
    catch (e) { fail('Cannot create folder'); return; }
    xhr.onreadystatechange = function () {
      if (xhr.readyState !== 4) return;
      if ((xhr.status >= 200 && xhr.status < 300) || xhr.status === 409) {
        done();
        return;
      }
      var text = '';
      try { text = xhr.responseText || ''; } catch (e) {}
      fail(xhr.status + ' ' + text);
    };
    xhr.send(null);
  }

  function flatItems(files) {
    var items = [];
    for (var i = 0; i < files.length; i++) {
      var file = files[i];
      var relative = file.webkitRelativePath;
      if (!relative) {
        var name = file.name;
        // Clipboard screenshots arrive as image.png/jpeg/...; rename them like
        // pad.js did so repeated pastes do not collide.
        if (!name || name.split('.')[0] === 'image') {
          var ext = 'png';
          if (file.type && file.type.indexOf('image/') === 0) {
            ext = file.type.substring(6);
            if (!ext || ext.indexOf('+') !== -1) ext = 'png';
          }
          name = new Date().getTime() + '-' + i + '.' + ext;
        }
        relative = name;
      }
      items.push({ file: file, relative: relative });
    }
    return items;
  }

  function uploadAll(files) {
    if (!files || !files.length) return;
    uploadItems(flatItems(files));
  }

  function uploadTree(files) {
    if (!files || !files.length) return;
    uploadItems(flatItems(files));
  }

  function uploadItems(items) {
    if (!items || !items.length) return;
    var made = {};
    var index = 0;
    function fail(message) { setStatus(message); }
    function next() {
      if (index >= items.length) { location.reload(); return; }
      var item = items[index++];
      var parts = splitPath(item.relative);
      if (!parts.length) { fail('Invalid folder path'); return; }
      for (var i = 0; i < parts.length; i++) {
        if (parts[i] === '.' || parts[i] === '..') { fail('Invalid folder path'); return; }
      }
      ensureDirs(parts, parts.length - 1, made, function () {
        setStatus('Uploading ' + item.relative);
        putFileAt(item.file, encodeSegments(parts, parts.length), next, fail);
      }, fail);
    }
    next();
  }

  function splitPath(value) {
    var parts = [];
    var start = 0;
    for (var i = 0; i <= value.length; i++) {
      if (i === value.length || value.charAt(i) === '/') {
        if (i > start) parts.push(value.substring(start, i));
        start = i + 1;
      }
    }
    return parts;
  }

  function encodeSegments(parts, count) {
    var encoded = '';
    for (var i = 0; i < count; i++) {
      if (i) encoded += '/';
      encoded += encodeURIComponent(parts[i]);
    }
    return encoded;
  }

  function ensureDirs(parts, count, made, done, fail) {
    var index = 0;
    function next() {
      if (index >= count) { done(); return; }
      var relative = encodeSegments(parts, index + 1);
      var key = 'd' + relative;
      if (made[key]) { index++; next(); return; }
      mkdirRequest(relative, function () {
        made[key] = 1;
        index++;
        next();
      }, fail);
    }
    next();
  }

  function collectEntry(entry, prefix, out, done) {
    if (entry.isFile) {
      entry.file(function (file) {
        out.push({ file: file, relative: prefix + file.name });
        done();
      }, function () { done(); });
      return;
    }
    if (!entry.isDirectory || !entry.createReader) { done(); return; }
    var reader = entry.createReader();
    function readBatch() {
      try {
        reader.readEntries(function (batch) {
          if (!batch.length) { done(); return; }
          var pending = batch.length;
          function childDone() { if (--pending === 0) readBatch(); }
          for (var i = 0; i < batch.length; i++) {
            collectEntry(batch[i], prefix + entry.name + '/', out, childDone);
          }
        }, function () { done(); });
      } catch (e) { done(); }
    }
    readBatch();
  }

  function collectEntries(entries, done) {
    var out = [];
    var pending = entries.length;
    if (!pending) { done(out); return; }
    function one() { if (--pending === 0) done(out); }
    for (var i = 0; i < entries.length; i++) {
      collectEntry(entries[i], '', out, one);
    }
  }

  function itemsFromData(data, done) {
    var entries = [];
    var files = [];
    if (data.items && data.items.length) {
      for (var i = 0; i < data.items.length; i++) {
        var item = data.items[i];
        if (item.kind !== 'file') continue;
        var entry = null;
        try { entry = item.webkitGetAsEntry ? item.webkitGetAsEntry() : null; } catch (e) {}
        if (entry) entries.push(entry);
        else {
          var file = item.getAsFile ? item.getAsFile() : null;
          if (file) files.push(file);
        }
      }
    }
    if (entries.length) { collectEntries(entries, done); return true; }
    if (files.length) { done(flatItems(files)); return true; }
    if (data.files && data.files.length) { done(flatItems(data.files)); return true; }
    return false;
  }

  function putTextAt(text, name) {
    name = name || '';
    var slash = Math.max(name.lastIndexOf('/'), name.lastIndexOf('\\'));
    if (slash >= 0) name = name.substring(slash + 1);
    if (!name) name = 'pasted-' + new Date().getTime() + '.txt';
    var xhr = createXhr();
    if (!xhr) { setStatus('XMLHttpRequest is not available'); return; }
    setStatus('Uploading ' + name);
    try { xhr.open('PUT', path + encodeURIComponent(name)); }
    catch (e) { setStatus('Cannot start upload'); return; }
    xhr.onreadystatechange = function () {
      if (xhr.readyState !== 4) return;
      if (xhr.status >= 200 && xhr.status < 300) { location.reload(); return; }
      var message = '';
      try { message = xhr.responseText || ''; } catch (e) {}
      setStatus(name + ': ' + xhr.status + ' ' + message);
    };
    try {
      xhr.setRequestHeader('Content-Type', 'text/plain; charset=utf-8');
      xhr.send(text);
    } catch (e) { setStatus(name + ': cannot send text'); }
  }

  function showTextDialog(text) {
    var dialog = byId('text-dialog');
    var body = byId('text-body');
    var name = byId('text-name');
    if (!dialog || !body) {
      var entered = prompt('Paste or type text:', text || '');
      if (entered !== null) putTextAt(entered, '');
      return;
    }
    body.value = text || '';
    if (name) name.value = 'pasted-' + new Date().getTime() + '.txt';
    dialog.style.display = 'block';
    try { body.focus(); } catch (e) {}
  }

  function hideTextDialog() {
    var dialog = byId('text-dialog');
    if (dialog) dialog.style.display = 'none';
  }

  function handleTransfer(data, allowText, preferFiles) {
    if (!data) return false;
    if (preferFiles && data.files && data.files.length) {
      uploadItems(flatItems(data.files));
      return true;
    }
    if (itemsFromData(data, function (items) { uploadItems(items); })) return true;
    if (allowText && data.getData) {
      var text = data.getData('text/plain');
      if (!text && data.getData('Text')) text = data.getData('Text');
      if (text) { showTextDialog(text); return true; }
    }
    return false;
  }

  if (canUpload) {
    var input = byId('file');
    var probe = createXhr();
    var fileApi = !!(input && input.files && probe && probe.upload);
    if (fileApi) {
      reveal(byId('js-tools'), '');
      if (input) addEvent(input, 'change', function () { uploadAll(input.files); });

      var folder = byId('folder');
      if (folder) {
        if (typeof folder.webkitdirectory === 'undefined') {
          var folderLabel = byId('folder-label');
          if (folderLabel) folderLabel.style.display = 'none';
        } else {
          addEvent(folder, 'change', function () { uploadTree(folder.files); });
        }
      }

      addEvent(byId('text-dialog'), 'click', function (event) {
        if (event.target === event.currentTarget) hideTextDialog();
      });

      var mkdir = byId('mkdir');
      if (mkdir) addEvent(mkdir, 'click', function () {
        var name = prompt('Folder name');
        if (!name) return;
        mkdirRequest(encodeURIComponent(name), function () {
          location.reload();
        }, function (message) {
          setStatus(message);
        });
      });

      var drop = byId('drop');
      if (drop) {
        reveal(drop, 'block');
        addEvent(document, 'dragenter', function (event) {
          if (event.preventDefault) event.preventDefault();
          addClass(drop, 'over');
        });
        addEvent(document, 'dragover', function (event) {
          if (event.preventDefault) event.preventDefault();
          addClass(drop, 'over');
        });
        addEvent(document, 'dragleave', function (event) {
          if (event.preventDefault) event.preventDefault();
          removeClass(drop, 'over');
        });
        addEvent(document, 'drop', function (event) {
          if (event.preventDefault) event.preventDefault();
          removeClass(drop, 'over');
          handleTransfer(event.dataTransfer, false, false);
        });
        addEvent(document, 'paste', function (event) {
          var target = event.target;
          if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA')) return;
          var data = event.clipboardData || window.clipboardData;
          if (handleTransfer(data, true, true)) {
            if (event.preventDefault) event.preventDefault();
          }
        });
      }

      var classic = byId('classic-upload');
      if (classic) classic.style.display = 'none';
      var classicText = byId('classic-text');
      if (classicText) classicText.style.display = 'none';
    }
  }

  // IE8/old engines render <details> children raw. Hide the transfer section
  // unless the native details/summary toggle exists.
  var transfer = byId('transfer-wrap');
  var detailsProbe = document.createElement('details');
  if (transfer && typeof detailsProbe.open === 'undefined') {
    try { transfer.style.display = 'none'; } catch (e) {}
  }

  // IE8 treats <time> as HTMLUnknownElement and throws "Unknown runtime
  // error" when innerText is assigned, so timestamps use a normal span.
  eachTag('span', function (node) {
    if (!hasClass(node, 'time')) return;
    var stamp = attr(node, 'data-ts');
    if (stamp === null || stamp === '') return;
    var date = new Date(Number(stamp) * 1000);
    if (!isNaN(date.getTime())) setText(node, date.toLocaleString());
  });

  var direction = 1;
  function rowData(row, key) {
    var value = attr(row, 'data-' + key);
    return value === null ? '' : value;
  }
  function sortBy(key) {
    var tbody = byId('rows');
    if (!tbody) return;
    var rows = [];
    var all = tbody.getElementsByTagName('tr');
    for (var i = 0; i < all.length; i++) {
      if (!hasClass(all[i], 'parent') && !hasClass(all[i], 'empty')) rows.push(all[i]);
    }
    rows.sort(function (a, b) {
      var left = rowData(a, key);
      var right = rowData(b, key);
      if (key === 'size' || key === 'ts') {
        return (Number(left) - Number(right)) * direction;
      }
      left = left.toLowerCase();
      right = right.toLowerCase();
      if (left < right) return -direction;
      if (left > right) return direction;
      return 0;
    });
    for (var j = 0; j < rows.length; j++) tbody.appendChild(rows[j]);
    direction = -direction;
  }
  eachTag('button', function (button) {
    var key = attr(button, 'data-sort');
    if (!key) return;
    addEvent(button, 'click', function () { sortBy(key); });
  });

  // Inline handlers keep the text dialog usable without attachEvent.
  window.syswebShowText = function () { showTextDialog(''); };
  window.syswebHideText = hideTextDialog;
  window.syswebTextUpload = function () {
    var body = byId('text-body');
    var name = byId('text-name');
    if (!body || !body.value) { setStatus('No text to upload'); return; }
    putTextAt(body.value, name ? name.value : '');
  };
})();
"###;

/// Render a directory listing into `out`.
///
/// `url_path` must be a normalized path that ends in `/`. Returns `false` only
/// when the fixed buffer cannot even hold the page chrome.
pub fn encode_path<const N: usize>(url_path: &[u8], out: &mut FixedBuf<N>) -> bool {
    url_encode_path(out, url_path)
}

pub fn render_head_prefix<const N: usize>(out: &mut FixedBuf<N>, url_path: &[u8]) -> bool {
    if !url_path.starts_with(b"/") || !url_path.ends_with(b"/") {
        return false;
    }
    if !out.push(b"<!doctype html>\n<html lang=\"en\">\n<head>\n") {
        return false;
    }
    out.push(b"<meta charset=\"utf-8\">\n")
        && out.push(b"<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n")
        && out.push(b"<meta name=\"color-scheme\" content=\"light dark\">\n")
        && out.push(b"<meta name=\"referrer\" content=\"no-referrer\">\n")
        && out.push(b"<title>Index of ")
        && escape_html(out, url_path)
        && out.push(b"</title>\n<style>")
}

pub fn render_head_suffix<const N: usize>(
    out: &mut FixedBuf<N>,
    url_path: &[u8],
    upload: bool,
    encoded_path: &[u8],
) -> bool {
    if !out.push(b"</style>\n<!--[if lt IE 9]><style>#transfer-wrap{display:none}</style><![endif]-->\n</head>\n<body data-path=\"")
        || !out.push(encoded_path)
        || !out.push(b"\" data-upload=\"")
        || !out.push(if upload { b"1" } else { b"0" })
        || !out.push(b"\">\n<header><a class=\"brand\" href=\"/\">sysweb</a>")
        || !out.push(b"<nav class=\"crumb\" aria-label=\"breadcrumb\">")
        || !render_crumb(out, url_path)
        || !out.push(b"</nav></header>\n<main>\n<h1>Index of <span class=\"path\">")
        || !escape_html(out, url_path)
        || !out.push(b"</span></h1>\n")
    {
        return false;
    }

    if upload {
        if !out.push(b"<form id=\"classic-upload\" class=\"tools\" method=\"post\" enctype=\"multipart/form-data\" action=\"")
            || !out.push(encoded_path)
            || !out.push(b"?sysweb-form=1\">")
            || !out.push(b"<label class=\"btn primary\">Upload (form)<input type=\"file\" name=\"file\"></label>")
            || !out.push(b"<button class=\"btn\" type=\"submit\">Upload</button>")
            || !out.push(b"</form>\n")
            || !out.push(b"<form id=\"classic-text\" class=\"tools\" method=\"get\" action=\"")
            || !out.push(encoded_path)
            || !out.push(b"?sysweb-text=1\">")
            || !out.push(b"<label>Text file <input name=\"name\" type=\"text\" value=\"pasted.txt\"></label>")
            || !out.push(b"<textarea name=\"text\" rows=\"4\" placeholder=\"Paste or type text\"></textarea>")
            || !out.push(b"<button class=\"btn\" type=\"submit\">Upload text</button></form>\n")
            || !out.push(b"<div id=\"js-tools\" class=\"tools js-only\">")
            || !out.push(b"<label class=\"btn primary\">Upload<input id=\"file\" type=\"file\" multiple></label>")
            || !out.push(b"<label id=\"folder-label\" class=\"btn\">Upload folder<input id=\"folder\" type=\"file\" webkitdirectory multiple></label>")
            || !out.push(b"<button id=\"paste-text\" class=\"btn\" type=\"button\" onclick=\"syswebShowText()\">Paste text</button>")
            || !out.push(b"<button id=\"mkdir\" class=\"btn\" type=\"button\">New folder</button>")
            || !out.push(b"<span id=\"status\" role=\"status\" aria-live=\"polite\"></span>")
            || !out.push(b"</div>\n<div id=\"drop\" class=\"js-only\">Drop files or folders here, or paste files/images/text</div>\n")
        {
            return false;
        }
    } else if !out.push(
        b"<p class=\"note\">Read-only. Start with <code>--upload</code> to enable uploads.</p>\n",
    ) {
        return false;
    }

    if !out.push(b"<table>\n<thead><tr>")
        || !out.push(b"<th><button data-sort=\"name\">Name</button></th>")
        || !out.push(b"<th><button data-sort=\"ts\">Modified</button></th>")
        || !out.push(b"<th><button data-sort=\"size\">Size</button></th>")
        || !out.push(b"<th><button data-sort=\"type\">Type</button></th>")
        || !out.push(b"</tr></thead>\n<tbody id=\"rows\">\n")
    {
        return false;
    }

    url_path == b"/" || render_parent(out, url_path)
}

pub fn render_tail_prefix<const N: usize>(
    out: &mut FixedBuf<N>,
    entries: usize,
    truncated: bool,
) -> bool {
    if entries == 0
        && !out.push(b"<tr class=\"empty\"><td colspan=\"4\">This directory is empty.</td></tr>\n")
    {
        return false;
    }
    if truncated
        && !out.push(
            b"<tr class=\"empty\"><td colspan=\"4\">Listing truncated; open a subdirectory or use the shell.</td></tr>\n",
        )
    {
        return false;
    }

    out.push(b"</tbody></table>\n</main>\n<footer>")
        && out.push(b"sysweb ")
        && out.push(crate::VERSION.as_bytes())
        && out.push(b" &middot; no_std &middot; no alloc &middot; syscalls")
        && out.push(b"</footer>\n<div id=\"transfer-wrap\"><details id=\"transfer\"><summary>Terminal transfer</summary><pre>")
        && out.push(b"# upload (when --upload is enabled)\ncurl -T FILE URL\n\n")
        && out.push(b"# Windows PowerShell (multipart POST; needs --upload)\n$f = \"C:\\filename.bin\"\n$w = New-Object System.Net.WebClient\n$w.UploadFile(\"URL\", $f)\n\n")
        && out.push(b"# download\ncurl -O URL</pre></details></div>\n")
        && out.push(b"<div id=\"text-dialog\" class=\"js-only\" role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"text-dialog-title\">")
        && out.push(b"<div class=\"dialog-panel\"><h2 id=\"text-dialog-title\">Paste text</h2>")
        && out.push(b"<label>File name <input id=\"text-name\" type=\"text\" value=\"pasted.txt\"></label>")
        && out.push(b"<textarea id=\"text-body\" rows=\"10\" placeholder=\"Paste or type text\"></textarea>")
        && out.push(b"<div class=\"dialog-actions\"><button id=\"text-upload\" class=\"btn primary\" type=\"button\" onclick=\"syswebTextUpload()\">Upload</button>")
        && out.push(b"<button id=\"text-cancel\" class=\"btn\" type=\"button\" onclick=\"syswebHideText()\">Cancel</button></div></div></div>\n<script>")
}

pub fn render_tail_suffix<const N: usize>(out: &mut FixedBuf<N>) -> bool {
    out.push(b"</script>\n</body>\n</html>\n")
}

fn render_crumb<const N: usize>(out: &mut FixedBuf<N>, url_path: &[u8]) -> bool {
    if url_path == b"/" {
        return out.push(b"<span class=\"here\">/</span>");
    }
    if !out.push(b"<a href=\"/\">/</a><span class=\"sep\">/</span>") {
        return false;
    }
    let mut href = FixedBuf::<MAX_PATH>::new();
    if !href.push(b"/") {
        return false;
    }
    for segment in url_path[1..].split(|&byte| byte == b'/') {
        if segment.is_empty() {
            continue;
        }
        if !url_encode_segment(&mut href, segment)
            || !href.push_byte(b'/')
            || !out.push(b"<a href=\"")
            || !out.push(href.as_slice())
            || !out.push(b"\">")
            || !escape_html(out, segment)
            || !out.push(b"</a><span class=\"sep\">/</span>")
        {
            return false;
        }
    }
    true
}

fn render_parent<const N: usize>(out: &mut FixedBuf<N>, url_path: &[u8]) -> bool {
    let mut parent = FixedBuf::<MAX_PATH>::new();
    if !parent_path(url_path, &mut parent) {
        return false;
    }
    if !out.push(
        b"<tr class=\"parent\" data-name=\"..\" data-ts=\"0\" data-size=\"0\" data-type=\"dir\">",
    ) || !out.push(b"<td class=\"name\"><a href=\"")
        || !out.push(parent.as_slice())
        || !out.push(b"\">../</a></td><td class=\"modified\">&mdash;</td>")
        || !out.push(b"<td class=\"size\">&mdash;</td><td class=\"type\">dir</td></tr>\n")
    {
        return false;
    }
    true
}

fn parent_path(url_path: &[u8], out: &mut FixedBuf<MAX_PATH>) -> bool {
    let without_trailing = &url_path[..url_path.len() - 1];
    let slash = without_trailing
        .iter()
        .rposition(|&byte| byte == b'/')
        .unwrap_or(0);
    url_encode_path(out, &url_path[..slash + 1])
}

pub fn render_entry<const N: usize>(
    out: &mut FixedBuf<N>,
    encoded_path: &[u8],
    name: &[u8],
    entry: DirEntry,
) -> bool {
    let is_dir = entry.kind == EntryKind::Dir;
    let is_link = entry.kind == EntryKind::Symlink;

    let mut href = FixedBuf::<MAX_PATH>::new();
    if !href.push(encoded_path) || !url_encode_segment(&mut href, name) {
        return false;
    }
    if is_dir && !href.push_byte(b'/') {
        return false;
    }

    let data_type: &[u8] = match entry.kind {
        EntryKind::Dir => b"dir",
        EntryKind::Symlink => b"link",
        EntryKind::File => b"file",
        EntryKind::Other => b"other",
    };
    let display_type: &'static [u8] = match entry.kind {
        EntryKind::Dir => b"dir",
        EntryKind::Symlink => b"link",
        EntryKind::File => file_type(name),
        EntryKind::Other => b"other",
    };

    let mut size_buf = [0u8; 32];
    let size: &[u8] = if entry.kind == EntryKind::File {
        let len = format_size(entry.len, &mut size_buf);
        &size_buf[..len]
    } else {
        b"\xe2\x80\x94" // em dash
    };

    let mut time_buf = [0u8; 20];
    let time_len = format_time(entry.mtime, &mut time_buf);

    if !out.push(b"<tr data-name=\"")
        || !escape_html(out, name)
        || !out.push(b"\" data-ts=\"")
        || !out.push_u64(entry.mtime.max(0) as u64)
        || !out.push(b"\" data-size=\"")
        || !out.push_u64(entry.len)
        || !out.push(b"\" data-type=\"")
        || !out.push(data_type)
        || !out.push(b"\"><td class=\"name\">")
    {
        return false;
    }

    if is_link {
        if !out.push(b"<span class=\"symlink\" title=\"symlinks are not served\">")
            || !escape_html(out, name)
            || !out.push(b"</span>")
        {
            return false;
        }
    } else {
        if !out.push(b"<a href=\"")
            || !out.push(href.as_slice())
            || !out.push(b"\">")
            || !escape_html(out, name)
        {
            return false;
        }
        if is_dir && !out.push_byte(b'/') {
            return false;
        }
        if !out.push(b"</a>") {
            return false;
        }
    }

    out.push(b"</td><td class=\"modified\"><span class=\"time\" data-ts=\"")
        && out.push_u64(entry.mtime.max(0) as u64)
        && out.push(b"\">")
        && out.push(&time_buf[..time_len])
        && out.push(b"</span></td><td class=\"size\">")
        && out.push(size)
        && out.push(b"</td><td class=\"type\">")
        && out.push(display_type)
        && out.push(b"</td></tr>\n")
}

fn file_type(name: &[u8]) -> &'static [u8] {
    let mime = mime::content_type(name);
    let end = mime
        .iter()
        .position(|&byte| byte == b';')
        .unwrap_or(mime.len());
    let mut essence = &mime[..end];
    while let [rest @ .., b' '] = essence {
        essence = rest;
    }
    if essence == b"application/octet-stream" {
        b"file"
    } else {
        essence
    }
}

fn escape_html<const N: usize>(out: &mut FixedBuf<N>, bytes: &[u8]) -> bool {
    for &byte in bytes {
        let replacement: &[u8] = match byte {
            b'&' => b"&amp;",
            b'<' => b"&lt;",
            b'>' => b"&gt;",
            b'"' => b"&quot;",
            b'\'' => b"&#39;",
            _ => {
                if !out.push_byte(byte) {
                    return false;
                }
                continue;
            }
        };
        if !out.push(replacement) {
            return false;
        }
    }
    true
}

pub(crate) fn url_encode_path<const N: usize>(out: &mut FixedBuf<N>, path: &[u8]) -> bool {
    url_encode(out, path, true)
}

fn url_encode_segment<const N: usize>(out: &mut FixedBuf<N>, segment: &[u8]) -> bool {
    url_encode(out, segment, false)
}

fn url_encode<const N: usize>(out: &mut FixedBuf<N>, bytes: &[u8], keep_slash: bool) -> bool {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for &byte in bytes {
        let unreserved = byte.is_ascii_alphanumeric()
            || byte == b'-'
            || byte == b'.'
            || byte == b'_'
            || byte == b'~'
            || (keep_slash && byte == b'/');
        if unreserved {
            if !out.push_byte(byte) {
                return false;
            }
        } else if !out.push_byte(b'%')
            || !out.push_byte(HEX[(byte >> 4) as usize])
            || !out.push_byte(HEX[(byte & 0x0f) as usize])
        {
            return false;
        }
    }
    true
}

fn format_size(value: u64, out: &mut [u8; 32]) -> usize {
    const UNITS: [&[u8]; 6] = [b"kB", b"MB", b"GB", b"TB", b"PB", b"EB"];
    let mut len = 0usize;

    if value < 1000 {
        len += write_u64(value, &mut out[len..]);
        out[len..len + 2].copy_from_slice(b" B");
        return len + 2;
    }

    let mut divisor = 1000u64;
    let mut unit = 0usize;
    while unit + 1 < UNITS.len() && value / divisor >= 1000 {
        divisor *= 1000;
        unit += 1;
    }

    let whole = value / divisor;
    let fraction = (value % divisor) * 10 / divisor;
    len += write_u64(whole, &mut out[len..]);
    if fraction != 0 {
        out[len] = b'.';
        out[len + 1] = b'0' + fraction as u8;
        len += 2;
    }
    out[len] = b' ';
    len += 1;
    out[len..len + UNITS[unit].len()].copy_from_slice(UNITS[unit]);
    len + UNITS[unit].len()
}

fn write_u64(mut value: u64, out: &mut [u8]) -> usize {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    let len = digits.len() - at;
    out[..len].copy_from_slice(&digits[at..]);
    len
}

/// Format a Unix timestamp as `YYYY-MM-DD HH:MM` (UTC). JavaScript upgrades it
/// to the viewer's local time when available.
fn format_time(timestamp: i64, out: &mut [u8; 20]) -> usize {
    // Clamp to 9999-12-31 so a hostile mtime cannot overflow the buffer.
    let seconds = timestamp.clamp(0, 253_402_300_799) as u64;
    let days = (seconds / 86_400) as i64;
    let rem = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;

    let mut len = 0usize;
    len += write_padded(year.max(0) as u64, 4, &mut out[len..]);
    out[len] = b'-';
    len += 1;
    len += write_padded(month as u64, 2, &mut out[len..]);
    out[len] = b'-';
    len += 1;
    len += write_padded(day as u64, 2, &mut out[len..]);
    out[len] = b' ';
    len += 1;
    len += write_padded(hour, 2, &mut out[len..]);
    out[len] = b':';
    len += 1;
    len += write_padded(minute, 2, &mut out[len..]);
    len
}

fn write_padded(mut value: u64, width: usize, out: &mut [u8]) -> usize {
    let mut digits = [b'0'; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (value % 10) as u8;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    let produced = digits.len() - at;
    let width = width.max(produced);
    let padding = width - produced;
    for slot in out[..padding].iter_mut() {
        *slot = b'0';
    }
    out[padding..width].copy_from_slice(&digits[at..]);
    width
}

/// Howard Hinnant's civil-from-days algorithm.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (year + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::{
        civil_from_days, format_size, format_time, render_entry, render_head_prefix,
        render_head_suffix, render_tail_prefix, render_tail_suffix, DirEntry, EntryKind, FixedBuf,
    };

    #[test]
    fn sizes_are_si() {
        let mut buf = [0u8; 32];
        let cases: &[(u64, &[u8])] = &[
            (0, b"0 B"),
            (999, b"999 B"),
            (1000, b"1 kB"),
            (1500, b"1.5 kB"),
            (1_000_000, b"1 MB"),
            (1_234_567, b"1.2 MB"),
            (2_000_000_000, b"2 GB"),
        ];
        for (value, expected) in cases {
            let len = format_size(*value, &mut buf);
            assert_eq!(&buf[..len], *expected, "size {value}");
        }
    }

    #[test]
    fn streaming_head_and_tail_fit_a_chunk() {
        const PIECE: usize = 8 * 1024;
        let mut head_prefix = FixedBuf::<PIECE>::new();
        assert!(render_head_prefix(&mut head_prefix, b"/dir/"));
        let mut head_suffix = FixedBuf::<PIECE>::new();
        assert!(render_head_suffix(
            &mut head_suffix,
            b"/dir/",
            true,
            b"/dir/"
        ));
        let mut tail_prefix = FixedBuf::<PIECE>::new();
        assert!(render_tail_prefix(&mut tail_prefix, 0, false));
        let mut tail_suffix = FixedBuf::<PIECE>::new();
        assert!(render_tail_suffix(&mut tail_suffix));
        for piece in [&head_prefix, &head_suffix, &tail_prefix, &tail_suffix] {
            assert!(piece.len() < PIECE, "piece={}", piece.len());
        }
    }

    #[test]
    fn entry_rendering_stops_at_buffer_overflow() {
        const PREFIX: &[u8] = b"<tr data-name=\"a.txt\" data-ts=\"0\" data-size=\"1\" data-type=\"file\"><td class=\"name\"><a href=\"/a.txt\">a.txt</a>";
        const MODIFIED: &[u8] = b"</td><td class=\"modified\"><span class=\"time\" data-ts=\"";
        let entry = DirEntry {
            name_len: 5,
            kind: EntryKind::File,
            len: 1,
            mtime: 0,
        };
        let mut full = FixedBuf::<512>::new();
        assert!(render_entry(&mut full, b"/", b"a.txt", entry));
        assert_eq!(
            full.as_slice(),
            b"<tr data-name=\"a.txt\" data-ts=\"0\" data-size=\"1\" data-type=\"file\"><td class=\"name\"><a href=\"/a.txt\">a.txt</a></td><td class=\"modified\"><span class=\"time\" data-ts=\"0\">1970-01-01 00:00</span></td><td class=\"size\">1 B</td><td class=\"type\">text/plain</td></tr>\n"
        );

        let mut truncated = FixedBuf::<{ PREFIX.len() + MODIFIED.len() - 1 }>::new();
        assert!(!render_entry(&mut truncated, b"/", b"a.txt", entry));
        assert_eq!(truncated.as_slice(), PREFIX);
    }

    #[test]
    fn times_are_utc() {
        let mut buf = [0u8; 20];
        let cases: &[(i64, &[u8])] = &[
            (0, b"1970-01-01 00:00"),
            (951_782_400, b"2000-02-29 00:00"),
            (1_700_000_000, b"2023-11-14 22:13"),
        ];
        for (timestamp, expected) in cases {
            let len = format_time(*timestamp, &mut buf);
            assert_eq!(&buf[..len], *expected, "time {timestamp}");
        }
    }

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(10_957), (2000, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(-1), (1969, 12, 31));
    }
}

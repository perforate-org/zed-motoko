([
  (line_comment)
  (block_comment)
] @injection.content
  (#set! injection.language "comment"))

; Doc comments are written in Markdown
((doc_comment) @injection.content
  (#set! injection.language "markdown-inline"))

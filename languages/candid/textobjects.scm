; services
(actor
  return_type: (actortype
    "{"
    (_)* @class.inside
    "}")) @class.around

; record and variant type definitions
(def
  (datatype
    (comptype
      (constype
        "{"
        (_)* @class.inside
        "}")))) @class.around

; methods
(methtype
  type: (_) @function.inside) @function.around

; comments
(comment)+ @comment.around

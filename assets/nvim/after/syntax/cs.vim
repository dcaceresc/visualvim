" Regular syntax matches respect comment and string regions.
syntax match VisualVimCall /\<\h\w*\ze\s*(/ display
" Look ahead only on this line. Leave the arguments to the C# syntax regions.
syntax match VisualVimCall /\<\h\w*\ze<\h[[:alnum:]_.,? \[\]<>]\{0,160}>\s*(/ display
syntax match VisualVimTypeArgument /\<\u\w*\>/ contained containedin=csGeneric,csNewType display
highlight default link VisualVimTypeArgument Type
" The built-in 'is' region otherwise treats the null pattern as a type.
syntax match VisualVimNullPattern /\sis\s\+\%(not\s\+\)\?null\>/ display
highlight default link VisualVimNullPattern Keyword
highlight default link VisualVimCall Function

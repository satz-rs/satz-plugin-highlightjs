;(function () {
  const provider = 'highlightjs'
  // Upstream class to the public hl-* class that Satz themes style.
  // No prototype, so only the names listed here can match.
  const classes = {
    __proto__: null,
    'hljs-comment': 'comment',
    'hljs-quote': 'comment',
    'hljs-doctag': 'comment',
    class_: 'type',
    'hljs-type': 'type',
    'hljs-built_in': 'type',
    'hljs-keyword': 'keyword',
    'hljs-meta': 'keyword',
    'hljs-section': 'keyword',
    'hljs-deletion': 'keyword',
    'hljs-string': 'string',
    'hljs-regexp': 'string',
    'hljs-char': 'string',
    'hljs-link': 'string',
    'hljs-addition': 'string',
    'hljs-number': 'number',
    'hljs-literal': 'constant',
    'hljs-symbol': 'constant',
    function_: 'function',
    'hljs-title': 'function',
    'hljs-tag': 'tag',
    'hljs-name': 'tag',
    'hljs-selector-tag': 'tag',
    'hljs-selector-id': 'tag',
    'hljs-selector-class': 'tag',
    'hljs-selector-attr': 'tag',
    'hljs-selector-pseudo': 'tag',
    'hljs-attr': 'attribute',
    'hljs-attribute': 'attribute',
    'hljs-property': 'attribute',
    'hljs-variable': 'variable',
    'hljs-template-variable': 'variable',
    'hljs-operator': 'operator',
    'hljs-punctuation': 'punctuation',
  }
  function highlight(text, language) {
    // Never guess: an unknown or missing language stays plain.
    if (!hljs.getLanguage(language)) return undefined
    return hljs.highlight(text, { language, ignoreIllegals: true }).value
  }
  function decorate(code) {
    // Already coloured, by a build-time highlighter or another browser one.
    if (code.childElementCount || code.dataset.satzHighlighted) return
    if (code.closest('[data-satz-highlight="off"]')) return
    const name = [...code.classList].find((c) => c.startsWith('language-'))
    if (!name) return
    const text = code.textContent
    if (!text.trim()) return
    const html = highlight(text, name.slice('language-'.length).toLowerCase())
    if (html === undefined) return
    const { content } = Object.assign(document.createElement('template'), { innerHTML: html })
    // Only accept spans around exactly the text the author wrote.
    if (!content.childElementCount || content.textContent !== text || content.querySelector(':not(span)')) return
    for (const span of content.querySelectorAll('span')) {
      // Keep classes only: Prism, for one, also writes title attributes.
      for (const { name } of [...span.attributes]) if (name !== 'class') span.removeAttribute(name)
      // The last known class is the most specific, as in "hljs-title class_".
      const kind = [...span.classList].map((c) => classes[c]).findLast(Boolean)
      if (kind) span.classList.add(`hl-${kind}`)
    }
    code.replaceChildren(content)
    code.dataset.satzHighlighted = provider
  }
  for (const code of document.querySelectorAll('pre > code[class*="language-"]')) {
    try {
      decorate(code)
    } catch (error) {
      // One bad grammar leaves its block plain and the rest still run.
      console.warn(`${provider}: code block left plain`, error)
    }
  }
})()

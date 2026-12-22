async () => {
  await document.fonts.ready
  await new Promise(resolve => setTimeout(resolve, 120))
  const frames = []
  for (const section of document.querySelectorAll('[data-component]')) {
    const clone = section.cloneNode(true)
    const originalInputs = section.querySelectorAll('input, textarea')
    clone.querySelectorAll('input, textarea').forEach((input, index) => {
      const original = originalInputs[index]
      if (input.tagName === 'TEXTAREA') input.textContent = original.value
      else input.setAttribute('value', original.value)
      input.setAttribute('readonly', '')
      input.setAttribute('tabindex', '-1')
    })
    clone.querySelectorAll('button:not(.wl-chart-data-toggle), [role="checkbox"], [role="switch"], [role="tab"]').forEach(element => element.setAttribute('tabindex', '-1'))
    const sourceCharts = section.querySelectorAll('.wl-chart')
    clone.querySelectorAll('.wl-chart').forEach((target, index) => {
      const source = sourceCharts[index]
      const layers = [...source.querySelectorAll('canvas')]
      if (!layers.length) return
      const canvas = document.createElement('canvas')
      canvas.width = layers[0].width
      canvas.height = layers[0].height
      const context = canvas.getContext('2d')
      for (const layer of layers) context.drawImage(layer, 0, 0)
      const image = document.createElement('img')
      image.src = canvas.toDataURL('image/png')
      image.alt = (source.getAttribute('aria-label') || '固定组件图表示例') + '；只读快照，非业务数据'
      image.width = canvas.width / devicePixelRatio
      image.height = canvas.height / devicePixelRatio
      image.style.cssText = 'display:block;max-width:none;margin:auto;'
      target.innerHTML = ''
      target.appendChild(image)
      target.style.cssText = 'width:100%;height:auto;overflow:auto;'
    })
    frames.push({ name: section.dataset.component, html: clone.outerHTML })
  }
  return {
    mode: document.documentElement.dataset.tone,
    viewport: [innerWidth, innerHeight],
    metadata: JSON.parse(document.getElementById('wl-reference-meta').textContent),
    navigation: document.querySelector('.wl-reference-index').outerHTML,
    frames,
    count: frames.length,
    fontLoaded: document.fonts.check('14px ChillRound'),
    overflow: document.documentElement.scrollWidth > innerWidth,
  }
}

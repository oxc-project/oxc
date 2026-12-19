html`<${For} each=${() => items}><li class="item">${() => content}</li><li class="item">more items</li></${For}>`;
html`<${Layout}><${Header} title="a long title attribute" /><main class="content">main content</main><//>`;
html`<${Wrapper}><${Item}>first</${Item}><${Item}>second</${Item}></${Wrapper}>`;

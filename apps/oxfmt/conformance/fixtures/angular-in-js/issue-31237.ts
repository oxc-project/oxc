import { Component } from '@angular/core';

const priceLabel = 'USD';

@Component({
    selector: 'app-price',
    template: `<span>\${{ item.price }}</span>`
})
export class PriceComponent {
    item = { price: 42 };
}

@Component({
    selector: 'app-cart',
    template: `<span>\${{ item.price }} \${{ item.qty }} x ({{ item.qty }} \${{ unit }})</span>`
})
export class CartComponent {
    item = { price: 3, qty: 2 };
    unit = 'USD';
}

@Component({
    selector: 'app-subst',
    template: `<span>\${{ total }} via \${priceLabel}</span>`
})
export class SubstComponent {
    total = 42;
}

@Component({
    selector: 'app-attr',
    template: `<div title="\${{ total }}">total</div>`
})
export class AttrComponent {
    total = 42;
}

@Component({
    selector: 'app-plain-dollar',
    template: `<p>$5 {{ unit }} \${{ unit }}</p>`
})
export class PlainDollarComponent {
    unit = 'USD';
}

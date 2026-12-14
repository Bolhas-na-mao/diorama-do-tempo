# Onde está o Sol

<p class="lead">Aponte o braço para o Sol. Duas medidas descrevem esse gesto: quanto o braço sobe e para que lado ele aponta. Com elas, dá para dizer onde o Sol está em qualquer momento.</p>

## Altura e direção

Quanto o braço sobe é a **altura** do Sol. Ela é medida em graus, a partir do horizonte. No nascer e no pôr do Sol, o braço fica rente ao horizonte, e a altura é 0°. Com o Sol bem em cima da cabeça, o braço aponta para cima, e a altura é 90°. Esse é o Sol a pino.

Quando a altura fica negativa, o Sol está abaixo do horizonte, escondido pelo próprio planeta. É noite.

Para que lado o braço aponta é a **direção**. Os astrônomos a chamam de azimute. Ela também é medida em graus, girando pelo horizonte a partir do norte. O leste fica em 90°, o sul em 180° e o oeste em 270°.

<figure>
<svg viewBox="0 0 560 310" role="img" aria-label="Uma pessoa no centro de um chão em perspectiva. Uma linha vai até o Sol. O ângulo dessa linha com o chão é a altura; o ângulo no chão, a partir do norte, é a direção.">
<ellipse cx="280" cy="210" rx="230" ry="70" fill="var(--bolhas-land)" fill-opacity="0.18" stroke="var(--figure-muted)"/>
<text x="280" y="128" text-anchor="middle">N</text>
<text x="280" y="300" text-anchor="middle">S</text>
<text x="528" y="215" text-anchor="middle">L</text>
<text x="32" y="215" text-anchor="middle">O</text>
<line x1="280" y1="210" x2="280" y2="145" stroke="var(--figure-muted)" stroke-dasharray="4 4"/>
<line x1="280" y1="210" x2="430" y2="190" stroke="var(--figure-line)" stroke-dasharray="4 4"/>
<line x1="430" y1="86" x2="430" y2="190" stroke="var(--figure-muted)" stroke-dasharray="2 4"/>
<line x1="280" y1="210" x2="430" y2="70" stroke="var(--bolhas-pink)" stroke-width="2"/>
<path d="M339.5 202.1 A60 60 0 0 0 323.9 169.1" fill="none" stroke="var(--bolhas-pink)" stroke-width="1.5"/>
<text x="350" y="182">altura</text>
<path d="M280 196 A46 14 0 0 1 322.1 204.4" fill="none" stroke="var(--figure-line)" stroke-width="1.5"/>
<text x="300" y="242">direção</text>
<circle cx="430" cy="70" r="16" fill="var(--bolhas-sun)"/>
<text x="456" y="62">Sol</text>
<circle cx="280" cy="210" r="4" fill="var(--figure-line)"/>
</svg>
<figcaption>A altura sobe a partir do horizonte. A direção gira pelo chão a partir do norte.</figcaption>
</figure>

## A hora solar

No Diorama, meio-dia é o momento em que o Sol chega ao ponto mais alto do dia. Essa é a **hora solar**.

O relógio do celular marca outra coisa. Ele segue o fuso horário, que dá a mesma hora a uma faixa larga do planeta. Dentro dessa faixa, cada cidade vê o Sol no ponto mais alto num momento diferente. Em São Paulo, isso acontece entre 11h50 e 12h20 do relógio, conforme a época do ano.

A Terra dá uma volta inteira, de 360°, em 24 horas. Então o céu gira 15° a cada hora. O quanto ele já girou desde o meio-dia é o **ângulo horário**, escrito *H*:

\\[ H = (\text{hora} - 12) \times 15° \\]

Às 9h, faltam três horas para o meio-dia, e *H* vale −45°. Às 18h, *H* vale +90°.

## A declinação

O Sol do meio-dia não passa sempre na mesma altura. Em São Paulo, ele fica quase em cima da cabeça em dezembro e a apenas 43° em junho.

A medida que descreve essa mudança é a **declinação**, escrita *δ*. Ela é a latitude do planeta onde o Sol está a pino naquele dia. Vai de 23,4° norte, em junho, até 23,4° sul, em dezembro. A página [As estações](estacoes.md) explica por quê.

## A conta

Três medidas bastam para calcular a altura do Sol: a latitude do lugar (*φ*), a declinação do dia (*δ*) e o ângulo horário (*H*). A fórmula vem da trigonometria esférica, a geometria das figuras desenhadas sobre uma esfera.

\\[ \sin(\text{altura}) = \sin\varphi \\, \sin\delta + \cos\varphi \\, \cos\delta \\, \cos H \\]

Ao meio-dia, *H* é zero, e a fórmula fica bem mais simples:

\\[ \text{altura ao meio-dia} = 90° - |\varphi - \delta| \\]

Ela mostra que o Sol do meio-dia fica mais baixo quanto mais longe você estiver da latitude onde ele está a pino. Em São Paulo (*φ* = −23,4°), no começo de dezembro (*δ* ≈ −23°), a conta dá quase 90°.

A direção sai de outra fórmula, com as mesmas três medidas.

## Conferido com dados reais

Comparamos as posições do Sol no Diorama com a calculadora solar da NOAA, a agência americana de oceanos e atmosfera, em vários dias e lugares. A diferença ficou abaixo de 0,1°. Para comparar: o próprio Sol ocupa cerca de 0,5° no céu.

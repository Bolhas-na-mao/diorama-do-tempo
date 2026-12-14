# Onde está o Sol

<p class="lead">Para dizer onde o Sol está no céu, bastam dois números: a altura e a direção. Os dois mudam com a hora, com o dia do ano e com o lugar de onde se olha.</p>

## Altura e direção

- **Altura**: o ângulo entre o horizonte e o Sol. Vale 0° no nascer e no pôr, e 90° quando o Sol está bem em cima da cabeça, o que se chama **a pino**. Abaixo de 0°, o Sol está escondido pelo planeta: é noite.
- **Direção**, também chamada de **azimute**: para que lado do horizonte olhar. Ela é medida a partir do norte, girando para o leste: norte é 0°, leste 90°, sul 180° e oeste 270°.

<figure>
<svg viewBox="0 0 560 310" role="img" aria-label="Um observador no centro de um chão em perspectiva. Uma linha vai até o Sol; o ângulo com o chão é a altura, e o ângulo no chão, a partir do norte, é a direção.">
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
<figcaption>A altura se mede de baixo para cima, a partir do horizonte. A direção se mede no chão, a partir do norte.</figcaption>
</figure>

## A hora solar

O Diorama usa a **hora solar**: meio-dia é o instante em que o Sol chega ao ponto mais alto do dia, naquele lugar.

O relógio comum funciona de outro jeito. Ele segue o **fuso horário**, que é a mesma hora para uma faixa larga do planeta, então o Sol não chega ao ponto mais alto ao mesmo tempo em todos os lugares dessa faixa. A diferença entre a hora do relógio e a hora solar pode passar de meia hora, conforme o lugar e a época do ano. A hora solar dispensa tudo isso: ela depende só do Sol.

A Terra dá uma volta completa, 360°, em 24 horas: são **15° por hora**. O quanto o céu já girou desde o meio-dia se chama **ângulo horário**, e costuma ser escrito como *H*:

\\[ H = (\text{hora} - 12) \times 15° \\]

Às 9h, *H* vale −45°: faltam três horas, ou 45°, para o meio-dia. Às 18h, vale +90°.

## A declinação

Ao longo do ano, o Sol não passa sempre pela mesma altura do céu. A **declinação**, escrita como *δ*, é a latitude da Terra onde o Sol está a pino naquele dia: cerca de 23,4° ao norte do equador em junho, e 23,4° ao sul em dezembro. O motivo está em [As estações](estacoes.md).

## A conta

Com três medidas, a **latitude** do lugar (*φ*), a **declinação** do dia (*δ*) e o **ângulo horário** da hora (*H*), a altura do Sol sai de uma única fórmula da trigonometria esférica:

\\[ \sin(\text{altura}) = \sin\varphi \\, \sin\delta + \cos\varphi \\, \cos\delta \\, \cos H \\]

Um jeito de ler a fórmula: ao meio-dia, *H* é zero, e ela se resume a

\\[ \text{altura ao meio-dia} = 90° - |\varphi - \delta| \\]

Ou seja, o Sol fica tão mais baixo quanto mais longe você estiver da latitude onde ele está a pino. Em São Paulo (*φ* = −23,4°), no começo de dezembro (*δ* ≈ −23°), o Sol do meio-dia fica a quase 90°: praticamente a pino.

A direção sai de uma conta parecida, com as mesmas três medidas.

## Conferido com dados reais

As posições do Sol no Diorama foram comparadas com a calculadora solar da NOAA, a agência americana de oceanos e atmosfera, em vários dias e lugares. A diferença ficou abaixo de 0,1°, menos do que um quinto do tamanho do próprio Sol no céu.

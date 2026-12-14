# Onde está o Sol

<p class="lead">Para dizer onde o Sol está no céu, usamos duas medidas: a altura, que indica quão acima do horizonte ele está, e a direção, que indica para que lado do horizonte devemos olhar. Esta página explica as duas e mostra como o Diorama as calcula a partir da hora, do dia do ano e da latitude.</p>

## Altura e direção

A **altura** é o ângulo entre o horizonte e o Sol. Quando o Sol está nascendo ou se pondo, ele fica sobre a linha do horizonte, e a altura é 0°. Ao longo da manhã ele sobe e a altura aumenta. Se ele chegar exatamente acima da nossa cabeça, a altura é de 90°, e dizemos que o Sol está a pino. À noite, o Sol fica abaixo do horizonte, e por isso a altura passa a ser negativa.

A **direção** indica para que lado do horizonte o Sol está. Ela também é um ângulo, medido a partir do norte e girando em direção ao leste. Assim, o norte corresponde a 0°, o leste a 90°, o sul a 180° e o oeste a 270°. Na astronomia, essa medida é chamada de azimute.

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
<figcaption>A altura é medida a partir do horizonte, e a direção, a partir do norte, ao longo do horizonte.</figcaption>
</figure>

## A hora solar

O Diorama usa a **hora solar**, na qual o meio-dia é o momento em que o Sol atinge a maior altura do dia. Ela é diferente da hora do relógio, porque o relógio segue o fuso horário: todas as cidades de um mesmo fuso marcam a mesma hora, embora o Sol passe pelo ponto mais alto em momentos diferentes em cada uma delas. Em São Paulo, por exemplo, o meio-dia solar acontece entre 11h50 e 12h20 do relógio, dependendo da época do ano.

Como a Terra completa uma volta (360°) em 24 horas, o céu parece girar 15° a cada hora. O ângulo que o céu já girou desde o meio-dia é chamado de **ângulo horário** e representado por *H*:

\\[ H = (\text{hora} - 12) \times 15° \\]

Às 9h, por exemplo, ainda faltam três horas para o meio-dia, e por isso *H* vale −45°.

## A declinação

A altura que o Sol alcança ao meio-dia muda ao longo do ano. Em São Paulo, o Sol do meio-dia fica quase exatamente acima da cabeça em dezembro, mas em junho ele fica bem mais baixo, a cerca de 43° do horizonte.

Essa variação é descrita pela **declinação** do Sol, representada por *δ*. A declinação é a latitude da Terra onde, naquele dia, o Sol fica a pino ao meio-dia. Ela vai de 23,4° ao norte do equador, em junho, até 23,4° ao sul, em dezembro. A causa dessa variação são as estações do ano, explicadas em [As estações](estacoes.md).

## O cálculo da altura

Conhecendo a latitude do lugar (*φ*), a declinação do dia (*δ*) e o ângulo horário (*H*), é possível calcular a altura do Sol com uma fórmula da trigonometria esférica, a parte da geometria que trata de ângulos e distâncias sobre a superfície de uma esfera:

\\[ \sin(\text{altura}) = \sin\varphi \\, \sin\delta + \cos\varphi \\, \cos\delta \\, \cos H \\]

Ao meio-dia, quando *H* é zero, a fórmula se simplifica bastante:

\\[ \text{altura ao meio-dia} = 90° - |\varphi - \delta| \\]

Essa versão simplificada mostra que o Sol do meio-dia fica mais baixo quanto maior for a distância entre a latitude do lugar e a latitude onde o Sol está a pino. Em São Paulo (*φ* = −23,4°), no início de dezembro (*δ* ≈ −23°), essa distância é quase zero, e o Sol do meio-dia fica praticamente a pino.

A direção do Sol é calculada por outra fórmula, a partir das mesmas três medidas.

## Comparação com dados reais

Para verificar os cálculos, comparamos as posições do Sol no Diorama com as da calculadora solar da NOAA, a agência dos Estados Unidos responsável pelo estudo dos oceanos e da atmosfera, em vários dias e lugares. A diferença ficou abaixo de 0,1°, o que equivale a menos de um quinto do tamanho aparente do Sol no céu.

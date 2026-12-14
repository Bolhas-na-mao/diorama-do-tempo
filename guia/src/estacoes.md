# As estações

<p class="lead">As estações existem porque o eixo da Terra é inclinado. Ao longo do ano, ora o hemisfério norte, ora o sul fica mais voltado para o Sol.</p>

## O eixo inclinado

A Terra gira em torno de um eixo imaginário que liga o polo norte ao polo sul. Esse eixo não fica em pé em relação à órbita: ele é inclinado **23,4°**. E aponta sempre para o mesmo lado do espaço, perto da Estrela Polar, durante o ano inteiro.

Por isso, em metade da órbita o polo norte fica inclinado para o lado do Sol, e na outra metade, para o lado oposto.

<figure>
<svg viewBox="0 0 560 230" role="img" aria-label="O Sol no centro e a Terra em dois lados da órbita, com o eixo inclinado sempre para o mesmo lado. À esquerda, em junho, o norte se inclina para o Sol; à direita, em dezembro, o sul.">
<ellipse cx="280" cy="115" rx="210" ry="55" fill="none" stroke="var(--figure-muted)" stroke-dasharray="4 5"/>
<circle cx="280" cy="115" r="26" fill="var(--bolhas-sun)"/>
<text x="280" y="164" text-anchor="middle">Sol</text>
<circle cx="70" cy="115" r="22" fill="var(--bolhas-night)"/>
<path d="M70 93 A22 22 0 0 1 70 137 Z" fill="var(--bolhas-sun)"/>
<g transform="rotate(23.4 70 115)">
<line x1="48" y1="115" x2="92" y2="115" stroke="var(--figure-line)" stroke-opacity="0.6"/>
<line x1="70" y1="81" x2="70" y2="149" stroke="var(--bolhas-pink)" stroke-width="2.5"/>
</g>
<text x="92" y="82">N</text>
<text x="70" y="28" text-anchor="middle" font-weight="600">Junho</text>
<text x="70" y="180" text-anchor="middle">verão no norte</text>
<text x="70" y="198" text-anchor="middle">inverno no sul</text>
<circle cx="490" cy="115" r="22" fill="var(--bolhas-night)"/>
<path d="M490 93 A22 22 0 0 0 490 137 Z" fill="var(--bolhas-sun)"/>
<g transform="rotate(23.4 490 115)">
<line x1="468" y1="115" x2="512" y2="115" stroke="var(--figure-line)" stroke-opacity="0.6"/>
<line x1="490" y1="81" x2="490" y2="149" stroke="var(--bolhas-pink)" stroke-width="2.5"/>
</g>
<text x="512" y="82">N</text>
<text x="490" y="28" text-anchor="middle" font-weight="600">Dezembro</text>
<text x="490" y="180" text-anchor="middle">inverno no norte</text>
<text x="490" y="198" text-anchor="middle">verão no sul</text>
</svg>
<figcaption>O eixo (em rosa) aponta sempre para o mesmo lado. O que muda é a posição da Terra na órbita.</figcaption>
</figure>

O hemisfério inclinado para o Sol recebe a luz mais de frente, por mais horas: é o **verão**. O outro recebe a luz mais inclinada, por menos horas: é o **inverno**.

## Não é a distância

A órbita da Terra é quase um círculo: a distância até o Sol varia só cerca de 3% ao longo do ano. E a Terra fica mais perto do Sol no começo de janeiro, em pleno inverno do hemisfério norte.

Se as estações viessem da distância, os dois hemisférios teriam verão ao mesmo tempo. O que muda de verdade é **o ângulo** com que a luz chega e **quantas horas** ela dura.

## A declinação ao longo do ano

A **declinação** é a latitude onde o Sol está a pino. Ela depende de duas coisas: a inclinação do eixo (*ε*, 23,4° na Terra) e a posição da Terra na órbita (*λ*), contada a partir do equinócio de março:

\\[ \sin\delta = \sin\varepsilon \\, \sin\lambda \\]

| Data (aproximada) | Nome | Declinação |
| --- | --- | --- |
| 20 de março | equinócio | 0° |
| 21 de junho | solstício | 23,4° N |
| 22 de setembro | equinócio | 0° |
| 21 de dezembro | solstício | 23,4° S |

Nos **equinócios**, o Sol está a pino no equador, e o dia e a noite têm quase a mesma duração em todo o planeta. Nos **solstícios**, o Sol chega ao ponto mais ao norte ou mais ao sul do ano.

A órbita não é um círculo perfeito: a Terra anda um pouco mais rápido quando está mais perto do Sol. O Diorama leva isso em conta ao calcular *λ*, e por isso as datas dos equinócios e dos solstícios saem certas.

## Trópicos e círculos polares

Duas famílias de linhas no mapa saem direto da inclinação do eixo:

- **Os trópicos**, a 23,4° do equador, ao norte (Câncer) e ao sul (Capricórnio): são os limites onde o Sol ainda pode ficar a pino. Entre eles, isso acontece em dois dias por ano; nos próprios trópicos, em um só. O Trópico de Capricórnio passa por São Paulo.
- **Os círculos polares**, a 66,6° (90° − 23,4°): a partir deles, há pelo menos um dia por ano em que o Sol não se põe, o **sol da meia-noite**, e outro em que ele não nasce, a **noite polar**.

No mapa do Diorama, essas linhas aparecem tracejadas.

## Com outro eixo

No Diorama, a inclinação do eixo pode ser trocada. Ela é a única coisa do planeta que muda: o ano, a órbita e a duração do dia continuam os da Terra.

- **Eixo em 0°**: não há estações. A declinação é sempre zero, o Sol passa sempre pelo mesmo caminho, e todo dia tem 12 horas de luz, em qualquer lugar.
- **Eixo em 90°**: as estações ficam extremas. Os trópicos e os círculos polares se encontram, e quase todo o planeta passa por meses de Sol sem se pôr e meses de noite.

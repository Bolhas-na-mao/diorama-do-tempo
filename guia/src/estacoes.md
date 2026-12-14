# As estações

<p class="lead">As estações do ano acontecem porque o eixo de rotação da Terra é inclinado. Por causa dessa inclinação, cada hemisfério passa metade do ano mais voltado para o Sol e a outra metade mais afastado dele.</p>

## O eixo inclinado

A Terra gira em torno de um eixo imaginário que passa pelos polos Norte e Sul. Esse **eixo** não é perpendicular ao plano da órbita, que é o caminho da Terra em volta do Sol: ele é inclinado cerca de 23,4° em relação a essa perpendicular.

Além disso, o eixo mantém sempre a mesma direção no espaço, apontando para perto da Estrela Polar. Por isso, conforme a Terra se desloca ao longo da órbita, muda o hemisfério que fica voltado para o Sol: em junho é o hemisfério norte, e em dezembro, o hemisfério sul.

<figure>
<svg viewBox="0 0 560 230" role="img" aria-label="O Sol no centro e a Terra em dois lados da órbita, com o eixo inclinado sempre para o mesmo lado. Em junho, à esquerda, o norte fica voltado para o Sol. Em dezembro, à direita, é o sul.">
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
<figcaption>O eixo (em rosa) mantém a mesma inclinação durante todo o ano; o que muda é a posição da Terra em relação ao Sol.</figcaption>
</figure>

No hemisfério voltado para o Sol, os raios de luz chegam mais diretamente ao chão e os dias são mais longos, o que caracteriza o verão. No hemisfério oposto, a luz chega mais inclinada e os dias são mais curtos, o que caracteriza o inverno.

## As estações não vêm da distância

É comum pensar que o verão acontece quando a Terra está mais perto do Sol, mas não é isso que acontece. A órbita da Terra é quase circular, e a distância até o Sol varia apenas cerca de 3% ao longo do ano. Na verdade, a Terra fica mais perto do Sol no início de janeiro, quando é inverno no hemisfério norte.

Se as estações dependessem da distância, os dois hemisférios teriam verão ao mesmo tempo. O que realmente determina as estações é o ângulo com que a luz do Sol chega a cada lugar e a duração do dia.

## A declinação ao longo do ano

Como vimos em [Onde está o Sol](onde-esta-o-sol.md), a **declinação** (*δ*) é a latitude onde o Sol fica a pino ao meio-dia. Ela varia ao longo do ano conforme a posição da Terra na órbita e pode ser calculada pela fórmula:

\\[ \sin\delta = \sin\varepsilon \\, \sin\lambda \\]

Nessa fórmula, *ε* é a inclinação do eixo, que na Terra vale 23,4°, e *λ* é a posição da Terra na órbita, medida em graus a partir do equinócio de março.

| Data aproximada | Momento | Declinação |
| --- | --- | --- |
| 20 de março | equinócio | 0° |
| 21 de junho | solstício | 23,4° N |
| 22 de setembro | equinócio | 0° |
| 21 de dezembro | solstício | 23,4° S |

Nos **equinócios**, o Sol fica a pino sobre a linha do equador, e o dia e a noite têm aproximadamente a mesma duração em todo o planeta. Nos **solstícios**, o Sol atinge a sua posição mais ao norte, em junho, ou mais ao sul, em dezembro.

Como a órbita da Terra não é um círculo perfeito, a velocidade da Terra também varia: ela se move um pouco mais rápido quando está mais perto do Sol. O Diorama considera essa variação no cálculo de *λ*, e por isso as datas dos equinócios e dos solstícios coincidem com as reais.

## Trópicos e círculos polares

A inclinação do eixo também define algumas linhas importantes do mapa da Terra.

Os **trópicos** ficam a 23,4° de latitude, ao norte do equador (Trópico de Câncer) e ao sul dele (Trópico de Capricórnio). Eles marcam os limites da região onde o Sol pode ficar a pino em algum dia do ano. O Trópico de Capricórnio passa pela cidade de São Paulo.

Os **círculos polares** ficam a 66,6° de latitude, ou seja, 90° − 23,4°. Entre eles e os polos, há pelo menos um dia por ano em que o Sol não se põe, conhecido como sol da meia-noite, e pelo menos um dia em que ele não nasce, conhecido como noite polar.

No mapa do Diorama, os trópicos e os círculos polares aparecem como linhas tracejadas.

## Com outra inclinação

No Diorama, é possível alterar a inclinação do eixo para ver como seria um planeta diferente. Somente a inclinação muda: a duração do ano, a órbita e a duração do dia continuam iguais às da Terra.

Sem inclinação (0°), não há estações. O Sol faz o mesmo caminho no céu todos os dias, e o dia e a noite duram 12 horas cada em quase todo o planeta.

Com o eixo inclinado 90°, as estações se tornam extremas: quase todas as regiões do planeta passam meses com o Sol sempre acima do horizonte e outros meses sem vê-lo.

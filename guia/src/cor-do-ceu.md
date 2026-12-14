# A cor do céu

<p class="lead">A cor do céu é a luz do Sol desviada pelo ar. Como o ar desvia mais a luz azul do que a vermelha, o céu é azul durante o dia, e o Sol fica alaranjado quando está perto do horizonte.</p>

## A luz desviada pelo ar

A luz do Sol é branca, ou seja, é a mistura de todas as cores. Ao atravessar a atmosfera, parte dessa luz encontra as moléculas do ar e é desviada para outras direções, um fenômeno chamado **espalhamento**. Quando olhamos para uma região do céu longe do Sol, enxergamos justamente essa luz que foi desviada na nossa direção.

As moléculas do ar são muito menores do que o comprimento de onda da luz, e nesse caso o espalhamento é muito mais forte para as cores de comprimento de onda curto. Esse tipo de espalhamento se chama **espalhamento de Rayleigh**, e a sua intensidade é proporcional a 1/λ⁴, em que λ é o comprimento de onda. Na prática, a luz azul é espalhada quase seis vezes mais do que a vermelha, e por isso a luz que chega de todas as direções do céu é predominantemente azul.

## O pôr do Sol

Quando o Sol está perto do horizonte, a sua luz atravessa uma camada de ar muito mais espessa até chegar a nós, várias dezenas de vezes maior do que ao meio-dia. Ao longo desse caminho, a maior parte da luz azul é espalhada para os lados antes de chegar ao observador, e o que resta é principalmente a luz laranja e vermelha.

<figure>
<svg viewBox="0 0 560 230" role="img" aria-label="Um observador no chão. Ao meio-dia, a luz do Sol atravessa uma camada fina de ar; no pôr do Sol, atravessa uma camada muito mais longa.">
<rect x="20" y="110" width="520" height="80" fill="var(--bolhas-night)" fill-opacity="0.35"/>
<line x1="20" y1="190" x2="540" y2="190" stroke="var(--figure-muted)"/>
<text x="530" y="128" text-anchor="end">atmosfera</text>
<circle cx="300" cy="30" r="16" fill="var(--bolhas-sun)"/>
<line x1="300" y1="48" x2="300" y2="188" stroke="var(--bolhas-sun)" stroke-width="2"/>
<text x="312" y="80">meio-dia: pouco ar no caminho</text>
<circle cx="36" cy="172" r="14" fill="#f0915a"/>
<line x1="52" y1="174" x2="296" y2="189" stroke="#f0915a" stroke-width="2"/>
<text x="60" y="160">pôr do Sol: muito ar no caminho</text>
<circle cx="300" cy="190" r="4" fill="var(--figure-line)"/>
</svg>
<figcaption>Perto do horizonte, a luz do Sol atravessa muito mais ar e perde a maior parte do azul no caminho.</figcaption>
</figure>

## O brilho em volta do Sol

Além das moléculas, o ar contém partículas maiores, como poeira, fumaça e gotículas de água. Elas espalham todas as cores de forma parecida, o que deixa o céu mais esbranquiçado perto do horizonte, e desviam a luz principalmente para a frente, na mesma direção em que ela já vinha. Por isso, a região do céu em volta do Sol fica mais clara do que o restante. Esse tipo de espalhamento, causado por partículas de tamanho próximo ao do comprimento de onda da luz, se chama **espalhamento de Mie**.

## Como o Diorama calcula o céu

Para cada direção do céu, o Diorama percorre o caminho do olhar através da atmosfera e soma a luz do Sol que é desviada em cada ponto desse caminho. Em cada ponto, ele considera quanta luz chegou do Sol até ali e quanta se perde do ponto até o observador, usando a densidade do ar naquela altura e as taxas de espalhamento medidas para cada cor.

O modelo considera que cada raio de luz é desviado apenas uma vez. No céu real, parte da luz é desviada várias vezes antes de chegar até nós, o que clareia o horizonte. Por isso, o Diorama mostra o céu a partir de alguns graus acima do horizonte, onde essa simplificação ainda dá um resultado próximo do real.

# Nascer, pôr e duração do dia

<p class="lead">O Sol nasce e se põe nos momentos em que a sua altura é zero, ou seja, quando ele cruza o horizonte. A partir da latitude e da declinação, é possível calcular esses momentos e, com eles, a duração do dia.</p>

## O cálculo

Na página [Onde está o Sol](onde-esta-o-sol.md), vimos a fórmula da altura do Sol. Para encontrar o nascer e o pôr, basta procurar o ângulo horário em que essa altura vale zero. Ao igualar a fórmula a zero e isolar o ângulo horário, chamado aqui de *H₀*, obtemos:

\\[ \cos H_0 = -\tan\varphi \\, \tan\delta \\]

Como o céu gira 15° por hora, o Sol leva *H₀*/15 horas para ir do nascer até o meio-dia, e o mesmo tempo para ir do meio-dia até o pôr. Assim, a duração do dia é:

\\[ \text{duração do dia} = \frac{2 H_0}{15°} \ \text{horas} \\]

Em São Paulo, no dia 11 de dezembro, o resultado é de 13 horas e 25 minutos, com o Sol nascendo às 5h17 e se pondo às 18h42 da hora solar.

## Os equinócios

Nos equinócios, a declinação é zero. Nesse caso, o lado direito da fórmula também é zero, *H₀* vale 90°, e o dia dura exatamente 12 horas, em qualquer latitude. É por isso que esses dias recebem o nome de equinócio, que significa "noite igual".

## Sol da meia-noite e noite polar

O cosseno de um ângulo só pode assumir valores entre −1 e 1. Perto dos polos, o produto da fórmula pode ficar fora desse intervalo, e então não existe nenhum ângulo horário em que a altura do Sol seja zero: o Sol nunca cruza o horizonte naquele dia.

Quando isso acontece no verão, o Sol passa as 24 horas acima do horizonte, o que se chama **sol da meia-noite**. No inverno, ele passa as 24 horas abaixo do horizonte, o que se chama **noite polar**. Na Terra, isso só ocorre além dos círculos polares, a mais de 66,6° de latitude.

## Uma pequena diferença em relação aos almanaques

O Diorama considera que o Sol nasce quando o seu centro chega ao horizonte. Os almanaques e as calculadoras costumam considerar a borda de cima do Sol e também a refração, o efeito da atmosfera que desvia a luz e faz o Sol parecer um pouco mais alto do que está. Por isso, o nascer calculado pelo Diorama acontece alguns minutos depois do que aparece nessas tabelas, e o pôr, alguns minutos antes.

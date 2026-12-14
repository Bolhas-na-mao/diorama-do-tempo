# O mapa

<p class="lead">O mapa-múndi da bancada mostra a Terra inteira e, sobre ela, a região onde é noite naquele momento. A fronteira entre o dia e a noite se move com a hora e muda de forma ao longo do ano.</p>

## A projeção

O mapa usa a **projeção equirretangular**, a mais simples de todas: a longitude vira a posição horizontal e a latitude vira a posição vertical, ambas em linha reta. Com isso, o mapa tem o dobro de largura em relação à altura, já que a longitude vai de −180° a 180° e a latitude, de −90° a 90°.

Toda projeção de uma esfera num plano distorce alguma coisa. Nesta, as regiões perto dos polos aparecem esticadas na horizontal, e a Antártida ocupa toda a faixa de baixo do mapa. Em compensação, as linhas de latitude são retas horizontais, o que facilita marcar a latitude escolhida.

## Onde é dia e onde é noite

Num momento qualquer, metade da Terra está voltada para o Sol e a outra metade está no escuro. A linha que separa as duas metades se chama **terminador**. Ao longo dela, o Sol está exatamente sobre o horizonte, nascendo de um lado e se pondo do outro.

Para desenhar o terminador, o Diorama usa a mesma condição do nascer e do pôr: a altura do Sol igual a zero. Para cada longitude, ele calcula a latitude em que isso acontece:

\\[ \tan(\text{latitude}) = -\frac{\cos H}{\tan\delta} \\]

Nessa fórmula, *H* é o ângulo horário do Sol naquela longitude e *δ* é a declinação. O resultado é a curva clássica dos mapas de dia e noite, centrada na longitude onde é meio-dia.

## A forma da curva ao longo do ano

Nos equinócios, quando a declinação é zero, o terminador passa pelos dois polos, e dia e noite ocupam faixas verticais de mesma largura. Perto dos solstícios, a curva fica mais ondulada: em dezembro, toda a região em volta do polo sul fica iluminada, enquanto a do polo norte fica no escuro; em junho, acontece o contrário.

## O lugar do quintal

O ponto branco sobre a linha de latitude marca o lugar do quintal. Como o Diorama usa a hora solar, a longitude não altera o céu nem a cena. Ela é usada apenas para posicionar a noite no mapa, e foi fixada na de São Paulo, que fica sobre o Trópico de Capricórnio, a latitude em que a cena começa.

As linhas tracejadas são os trópicos e os círculos polares, que mudam de lugar quando a inclinação do eixo é alterada.

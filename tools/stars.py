"""Gera src/stars.rs a partir do Yale Bright Star Catalog, 5ª edição.

O catálogo é de domínio público e pode ser baixado em
http://tdc-www.harvard.edu/catalogs/ybsc5.gz (descompacte antes de usar).

Uso: python3 tools/stars.py caminho/para/ybsc5 > src/stars.rs
"""

import sys

# Só as estrelas mais brilhantes que isto. Quanto maior a magnitude, mais fraca a estrela.
FAINTEST = 4.5


def parse(line):
    """Lê uma linha de colunas fixas. Devolve None para as linhas sem posição."""
    if not line[75:90].strip() or not line[102:107].strip():
        return None
    # Ascensão reta (J2000): horas, minutos e segundos, convertidos em graus.
    hours = int(line[75:77]) + int(line[77:79]) / 60 + float(line[79:83]) / 3600
    right_ascension = hours * 15
    # Declinação (J2000): sinal, graus, minutos e segundos.
    sign = -1 if line[83] == "-" else 1
    declination = sign * (int(line[84:86]) + int(line[86:88]) / 60 + int(line[88:90]) / 3600)
    magnitude = float(line[102:107])
    # O índice de cor B-V: negativo é azulado, acima de 1 é alaranjado. Falta em algumas.
    color = line[109:114].strip()
    color = float(color) if color else 0.6
    return right_ascension, declination, magnitude, color


def main():
    with open(sys.argv[1], encoding="ascii") as catalog:
        stars = [star for star in map(parse, catalog) if star and star[2] <= FAINTEST]
    stars.sort(key=lambda star: star[2])

    print("//! Gerado por tools/stars.py a partir do Yale Bright Star Catalog, 5ª edição.")
    print("//! Não edite à mão: rode o script de novo.")
    print()
    print("// Algumas magnitudes, como 3,14, parecem constantes da matemática para o clippy. Não são.")
    print("#![allow(clippy::approx_constant)]")
    print()
    print("use crate::star::Star;")
    print()
    print(f"/// As {len(stars)} estrelas mais brilhantes do céu, da mais forte para a mais fraca.")
    print(f"pub const STARS: [Star; {len(stars)}] = [")
    for right_ascension, declination, magnitude, color in stars:
        print(f"    Star::new({right_ascension:.3f}, {declination:.3f}, {magnitude:.2f}, {color:.2f}),")
    print("];")


main()

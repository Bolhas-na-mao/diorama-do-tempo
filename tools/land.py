"""Gera src/land.rs a partir dos continentes do Natural Earth (1:110 milhões).

Os dados são de domínio público e podem ser baixados em
https://raw.githubusercontent.com/nvkelso/natural-earth-vector/master/geojson/ne_110m_land.geojson

Uso: python3 tools/land.py caminho/para/ne_110m_land.geojson > src/land.rs
"""

import json
import math
import sys

# Quanto um ponto pode se afastar da linha simplificada, em graus. No globo da bancada,
# um pixel cobre mais de 1 grau: menos que isso não aparece.
TOLERANCE = 0.8

# Ilhas menores que isto, na maior das duas medidas, em graus, ficam de fora.
SMALLEST = 3.0


def distance_to_segment(point, start, end):
    """Distância de um ponto até o segmento entre start e end, em graus (no plano)."""
    (px, py), (ax, ay), (bx, by) = point, start, end
    dx, dy = bx - ax, by - ay
    length = dx * dx + dy * dy
    if length == 0:
        return math.hypot(px - ax, py - ay)
    t = max(0, min(1, ((px - ax) * dx + (py - ay) * dy) / length))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def simplify(points):
    """Douglas-Peucker: guarda as pontas e, entre elas, só o ponto mais distante, se precisar."""
    if len(points) < 3:
        return points
    start, end = points[0], points[-1]
    farthest, index = 0, 0
    for i in range(1, len(points) - 1):
        distance = distance_to_segment(points[i], start, end)
        if distance > farthest:
            farthest, index = distance, i
    if farthest <= TOLERANCE:
        return [start, end]
    return simplify(points[: index + 1])[:-1] + simplify(points[index:])


def outlines(path):
    with open(path, encoding="utf-8") as file:
        data = json.load(file)
    for feature in data["features"]:
        geometry = feature["geometry"]
        polygons = [geometry["coordinates"]]
        if geometry["type"] == "MultiPolygon":
            polygons = geometry["coordinates"]
        for polygon in polygons:
            # Só o contorno de fora; os buracos (lagos) não aparecem nesse tamanho.
            yield polygon[0]


def main():
    shapes = []
    for ring in outlines(sys.argv[1]):
        longitudes = [point[0] for point in ring]
        latitudes = [point[1] for point in ring]
        if max(max(longitudes) - min(longitudes), max(latitudes) - min(latitudes)) < SMALLEST:
            continue
        # O contorno é fechado: o último ponto repete o primeiro e não precisa ir junto.
        simple = simplify(ring)[:-1]
        if len(simple) >= 3:
            shapes.append(simple)
    shapes.sort(key=len, reverse=True)

    points = sum(len(shape) for shape in shapes)
    print("//! Gerado por tools/land.py a partir do Natural Earth (1:110 milhões).")
    print("//! Não edite à mão: rode o script de novo.")
    print()
    print(f"/// Os contornos dos continentes e das ilhas grandes: {len(shapes)} formas, {points} pontos.")
    print("/// Cada ponto é [longitude, latitude], em graus.")
    print("// A tabela é gerada: o formatador não precisa arrumá-la.")
    print("#[rustfmt::skip]")
    print("pub const LAND: &[&[[f32; 2]]] = &[")
    for shape in shapes:
        print("    &[")
        for longitude, latitude in shape:
            print(f"        [{longitude:.1f}, {latitude:.1f}],")
        print("    ],")
    print("];")


main()

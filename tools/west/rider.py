"""Horse joint keyframes and the rider palette, in side elevation."""

# Gallop keys describe the leg from elbow or stifle to the last joint above
# the hoof. Each leg starts its cycle at touchdown and travels eight pixels
# back per frame while bearing weight. Forelegs fold back, hocks fold forward.
FORE = (
    ((62, 44), (70, 54), (77, 65)),
    ((61, 45), (66, 55), (69, 65)),
    ((59, 45), (61, 55), (61, 65)),
    ((56, 44), (56, 55), (53, 65)),
    ((55, 43), (52, 54), (45, 64)),
    ((54, 42), (50, 52), (40, 59)),
    ((55, 41), (54, 52), (43, 54)),
    ((56, 42), (59, 52), (48, 50)),
    ((58, 43), (65, 51), (55, 47)),
    ((60, 44), (71, 48), (62, 50)),
    ((63, 44), (74, 47), (70, 55)),
    ((63, 43), (74, 47), (79, 58)),
)
HIND = (
    ((43, 45), (40, 55), (48, 65)),
    ((41, 47), (34, 56), (40, 65)),
    ((39, 48), (29, 56), (32, 65)),
    ((37, 47), (26, 55), (24, 65)),
    ((34, 46), (22, 53), (16, 63)),
    ((31, 45), (19, 51), (10, 59)),
    ((30, 45), (17, 51), (7, 54)),
    ((30, 46), (18, 53), (10, 55)),
    ((32, 46), (21, 54), (18, 61)),
    ((36, 44), (25, 52), (30, 60)),
    ((40, 42), (33, 50), (41, 56)),
    ((42, 43), (39, 52), (48, 60)),
)

# Shadow, bay coat and leather, reflected skylight, sun on the right edges.
INK, BLACK, SHADE = "#140f20", "#25192a", "#40202b"
DARK, BAY, SORREL, AMBER = "#692e2c", "#a14b32", "#d06c3a", "#f59e4b"
GOLD, CREAM = "#ffca71", "#ffedb2"
BLUE, TEAL, SKY = "#273748", "#437075", "#82a096"
RED, SCARLET, FLAME = "#ad1723", "#fc3022", "#ff793b"

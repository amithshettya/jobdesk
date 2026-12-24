---
name: building-cost-estimate
description: Estimate Karnataka small-town house construction, interior, and open-floor shell costs from footprint and floor count using quantity-based math instead of guessed per-sqft rates.
---

# Building cost estimate, Karnataka small town

Answer construction cost questions for a small-town Karnataka house. Do the quantity math. Do not quote only a single per-sqft market rate.

## Inputs to confirm or assume

Use stated values. Otherwise state these defaults in the reply:

- Footprint in sqft, default 1,200 sqft, 30x40 ft.
- Column count, default 10 on a 10-12 ft grid.
- Soil bearing capacity, default 150 kN/m².
- Storey height, default 3.2 m clear, 3.5 m column length.
- Current build and future floor count.
- Labour contract, you buy materials, or contractor turnkey.

## Rate table

Use these rates for 2026 small-town Karnataka. Say they are estimates and local quotes vary 15-25 percent.

| Item | Rate |
|---|---|
| Cement | Rs 420 per bag |
| TMT steel | Rs 70 per kg, Rs 73 per kg with binding and bar bending labour |
| M-sand | Rs 1,600 per m³ |
| Coarse aggregate | Rs 1,300 per m³ |
| Site-mix concrete M20 all-in | Rs 6,500 per m³ |
| Shuttering, plywood, with labour | Rs 600 per m² of contact area |
| Brick wall 230 mm, brick, mortar, labour | Rs 230-280 per sqft of wall |
| Plaster both faces | Rs 30-40 per sqft |
| Roof waterproofing | Rs 45 per sqft |
| Steel consumption in RCC frame | 80-100 kg per m³ |
| Shuttering contact area | slab soffit 1, beam sides 0.35, column faces 0.13, in m² per sqft of floor |

## Full house construction

Standard contractor finish includes bricks, plaster, flooring, doors, windows, basic electrical and plumbing, painting.

| Finish | Per sqft |
|---|---|
| Basic | Rs 1,200-1,400 |
| Standard | Rs 1,600-1,900 |
| Premium | Rs 2,200-3,000 |

Labour contract self-build cuts 15-20 percent.

## Interiors

Separate from construction. Covers modular kitchen, wardrobes, false ceiling, TV and puja units, light fittings, furniture, curtains.

| Level | Per sqft |
|---|---|
| Basic | Rs 250-400 |
| Mid | Rs 500-800 |
| Premium | Rs 1,000 and up |

Line items: modular kitchen Rs 1.5-3 L, wardrobe Rs 40-70k each, false ceiling Rs 70-120 per sqft.

## Open floor shell, two extra floors, roof only

Open floor means columns, beams, slabs, roof waterproofing, parapet, staircase continuation. No brick walls, no plaster, no flooring, no doors or windows, no electrical fittings, no plumbing, no painting.

### Provision math, cast stubs at first pour

The existing house footings and ground-floor columns must be designed for the final floor count. Leaving column stubs and starter bars lets a column continue later. Drilling and welding a column joint is not allowed.

Column load, default values:

- Tributary area = footprint / column count, default 120 sqft = 11.1 m².
- Existing ground floor plus roof, walls and finishes: 2 levels x 11.1 m² x 10 kN/m² = 222 kN. Factored 1.5 = 333 kN.
- Two future open floors: 2 levels x 11.1 m² x 7 kN/m² = 155 kN. Factored 1.5 = 233 kN.
- Total G+2 design load = 566 kN per column.

| Item | G+0 | G+2 | Extra cost |
|---|---|---|---|
| Footing area at 150 kN/m² | 2.2 m², 1.5x1.5 m | 3.8 m², 1.95x1.95 m | |
| Footing thickness | 300 mm | 450 mm | |
| Footing concrete per column | 0.68 m³ | 1.71 m³ | 10.3 m³ = Rs 67,000 |
| Footing steel per column | 37 kg | 120 kg | 830 kg = Rs 58,000 |
| Excavation, PCC, labour | | | Rs 20,000 |
| Ground column, 3.5 m | 230x230, 4-T16, 0.185 m³, 31 kg | 230x300, 6-T16, 0.242 m³, 44 kg | 10 columns = Rs 14,000 |
| Column stubs 750 mm with starter bars | | | Rs 22,000 per 10 stubs |
| Sleeves, staircase slab opening, collar | | | Rs 15,000 |
| **Total provision** | | | **Rs 1.96 L** |

State the retrofit comparison when the user asks whether to provision now:

- Column jacketing, 10 columns, 230x230 to 350x350: Rs 12,600 each = Rs 1.26 L.
- Break tiles, plaster, paint repair: Rs 50,000.
- Footing enlargement under a standing house: Rs 1-1.5 L side footings, or Rs 3-5 L underpinning.
- Engineer and approvals: Rs 50,000-1 L.
- Retrofit total: Rs 4-8 L and the house gets damaged.

Provision costs Rs 2 L now. Retrofit costs Rs 4-8 L later. The provision wins by Rs 2-6 L when the floors get built. If the floors never get built, the provision is sunk.

Rules for the reply: footings and columns sized for final height, starter bars use a lap of 45-50 times bar diameter, column grid fixed now, sanctioned panchayat plan shows the future floors, waterproof around stubs, cap starter bars.

### Bare open floor bill, per 1,200 sqft floor

Use quantity-based math. Never quote only Rs 900-1,300 per sqft, which is a peak turnkey rate.

| Item | Quantity | Rate | Cost |
|---|---|---|---|
| Concrete: columns 2.2 m³, beams 6.3 m³, slab 11.5 m³ | 20 m³ | Rs 6,500/m³ | Rs 1,31,000 |
| Cement part of concrete | 160 bags | Rs 420 | Rs 67,200 |
| Steel: slab 0.69 t, beams 1.10 t, columns 0.35 t, laps and wastage 8 percent | 2,300 kg | Rs 73/kg all-in | Rs 1,68,000 |
| Shuttering: slab soffit, beam sides, column faces | 152 m² | Rs 600/m² | Rs 91,000 |
| Lifting and scaffolding for upper floor | | | Rs 30,000 |
| Curing, finishing, sundries | | | Rs 15,000 |
| **Bare frame per floor** | | | **Rs 4.35 L = Rs 363 per sqft** |
| Waterproofing, top roof only, averaged | 1,200 sqft | Rs 45/sqft | Rs 27,000 |
| Parapet 140 rft x 3 ft, averaged over 2 floors | | | Rs 60,000 |
| **Labour contract total** | | | **Rs 5.2 L = Rs 435 per sqft** |
| Contractor margin 12 percent, GST 18 percent, supervision | | | Rs 590-625 per sqft |

Scale per sqft: concrete 0.017 m³ per sqft, steel 1.9 kg per sqft, shuttering 0.13 m² per sqft, bare frame Rs 360-420 per sqft.

Two open floors, 2,400 sqft:

| Method | Per sqft | Cost |
|---|---|---|
| Labour contract, you buy materials | Rs 435-500 | Rs 10.5-12 L |
| Contractor turnkey | Rs 600-750 | Rs 14.5-18 L |

## Worked combined total, 1,200 sqft house

| Item | Cost |
|---|---|
| Ground floor, standard finish, 1,200 x Rs 1,700 | Rs 20.4 L |
| Interiors, basic to mid, 1,200 x Rs 400 | Rs 4.8 L |
| Provision for two future floors | Rs 2.0 L |
| Two open floors, bare frame and roof | Rs 12-18 L |
| Approvals and contingency | Rs 2-3 L |
| **Total** | **Rs 41-48 L** |

## Reply rules

1. Lead with assumptions: footprint, columns, soil bearing capacity, current and future floors.
2. Show the quantity math in tables. State every rate used.
3. Give a self-build range and a turnkey range. Label which one.
4. State the range as an estimate. Tell the user to get 2-3 local quotes.
5. Mention two conditions that can break the number: foundation not designed for future floors, and panchayat plan not sanctioned for future floors.
6. Do not present a single per-sqft rate as the answer. Derive the total from quantities.

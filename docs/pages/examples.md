# Worked examples

Four calculations from daily coating work, each with its numbers, units and printed result.

## Find the thickness of an anti-reflection film

A film with index 1.38 sits on glass. Green light has a wavelength of 550 nm. The light hits the film straight on, at normal incidence, so the tangential index is 0.0.

```rust
use ricemath_thinfilm::{Error, quarter_wave_thickness};

fn main() -> Result<(), Error> {
    let thickness = quarter_wave_thickness(1.38, 550.0, 0.0)?;
    println!("Thickness: {thickness:.4} nm");
    Ok(())
}
```

```python
from pyrmaththinfilm import quarter_wave_thickness

thickness = quarter_wave_thickness(1.38, 550.0, 0.0)
print(f"Thickness: {thickness:.4f} nm")
```

```text
Thickness: 99.6377 nm
```

Coat the glass with a film this thick, and green light reflects least.

## Find the angle where glass reflects no P-polarized light

Light goes from air (index 1.0) into glass (index 1.52). The angle is in degrees.

```rust
use ricemath_thinfilm::{Error, brewster_angle};

fn main() -> Result<(), Error> {
    let angle = brewster_angle(1.0, 1.52)?.to_degrees();
    println!("Brewster angle: {angle:.4} degrees");
    Ok(())
}
```

```python
import math
from pyrmaththinfilm import brewster_angle

angle = math.degrees(brewster_angle(1.0, 1.52))
print(f"Brewster angle: {angle:.4f} degrees")
```

```text
Brewster angle: 56.6593 degrees
```

At this angle, the glass reflects only S-polarized light.

## Find the angle above which light stays inside glass

Light inside glass (index 1.52) goes out into air (index 1.0). The angle is in degrees.

```rust
use ricemath_thinfilm::{Error, critical_angle};

fn main() -> Result<(), Error> {
    let angle = critical_angle(1.52, 1.0)?.to_degrees();
    println!("Critical angle: {angle:.4} degrees");
    Ok(())
}
```

```python
import math
from pyrmaththinfilm import critical_angle

angle = math.degrees(critical_angle(1.52, 1.0))
print(f"Critical angle: {angle:.4f} degrees")
```

```text
Critical angle: 41.1395 degrees
```

Light inside the glass that hits the surface at a larger angle does not leave the glass.

## Find the reflectance of a 10-pair mirror

The mirror has 10 pairs of layers. The high index is 2.35, and the low index is 1.46. Air (index 1.0) is on one side and glass (index 1.52) is on the other. The layers are one quarter of the design wavelength thick.

```rust
use ricemath_thinfilm::{Error, bragg_reflectance};

fn main() -> Result<(), Error> {
    let reflectance = bragg_reflectance(2.35, 1.46, 10, 1.0, 1.52)?;
    println!("Mirror reflectance: {reflectance:.4}");
    Ok(())
}
```

```python
from pyrmaththinfilm import bragg_reflectance

reflectance = bragg_reflectance(2.35, 1.46, 10, 1.0, 1.52)
print(f"Mirror reflectance: {reflectance:.4f}")
```

```text
Mirror reflectance: 0.9998
```

At the design wavelength, the mirror reflects 99.98 percent of the light.

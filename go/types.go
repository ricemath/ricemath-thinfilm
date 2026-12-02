package thinfilm

// Layer holds a dimensionless index n+i*k and thickness in the wavelength unit.
// Optical callers validate n>0, k>=0 and thickness>=0; this type returns no errors.
type Layer[T Float] struct {
	Index     Complex[T] // Index is the dimensionless refractive index n+i*k.
	Thickness T          // Thickness is the layer thickness in the wavelength unit.
}

// NewLayer returns (index, thickness) unchanged, without validation or errors.
// The index is dimensionless; thickness and wavelength use the same length unit.
func NewLayer[T Float](index Complex[T], thickness T) Layer[T] {
	return Layer[T]{Index: index, Thickness: thickness}
}

// Polarization is the dimensionless electric-field orientation; it returns no errors.
type Polarization int

const (
	// PolarizationS denotes electric field normal to the incidence plane (TE).
	PolarizationS Polarization = iota
	// PolarizationP denotes electric field parallel to the incidence plane (TM).
	PolarizationP
)

// String returns "s" or "p", or "unknown" for an invalid value; no units or errors.
func (p Polarization) String() string {
	switch p {
	case PolarizationS:
		return "s"
	case PolarizationP:
		return "p"
	default:
		return "unknown"
	}
}

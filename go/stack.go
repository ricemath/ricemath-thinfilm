package thinfilm

import "math"

type stackWave[T Float] struct {
	reflection, transmission Complex[T]
	tangential               T
}

type stackVisit[T Float] func(j int, g, e1, x, t, den Complex[T])

func checkStackAngle[T Float](angle T) error {
	if e := checkFinite("angle", angle); e != nil {
		return e
	}
	if angle < 0 || angle >= T(math.Pi)*T(.5) {
		return &InvalidInputError{Name: "angle", Reason: "must be at least 0 and less than pi/2"}
	}
	return nil
}

func checkStack[T Float](ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) error {
	if e := checkPositive("ambient", ambient); e != nil {
		return e
	}
	for _, l := range layers {
		if e := firstError(checkIndex("layers", l.Index), checkNonNegative("layers", l.Thickness)); e != nil {
			return e
		}
	}
	return firstError(checkIndex("substrate", substrate), checkPositive("wavelength", wavelength), checkStackAngle(angle))
}

// stackRecursion is the Airy recursion of the Rust module doc, last layer first.
func stackRecursion[T Float](p Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, visit stackVisit[T]) (stackWave[T], error) {
	if e := checkStack(ambient, layers, substrate, wavelength, angle); e != nil {
		return stackWave[T]{}, e
	}
	xi := ambient * sin(angle)
	incident := ComplexReal(ambient)
	last := incident
	if len(layers) > 0 {
		last = layers[len(layers)-1].Index
	}
	r, t := coefficients(p, last, substrate, xi)
	for j := len(layers) - 1; j >= 0; j-- {
		l, before := layers[j], incident
		if j > 0 {
			before = layers[j-1].Index
		}
		beta := qOf(l.Index, xi).Scale((T(math.Pi) * T(2)) * (l.Thickness / wavelength))
		e1 := beta.Cis()
		e2 := e1.Mul(e1)
		rj, tj := coefficients(p, before, l.Index, xi)
		x := r.Mul(e2)
		den := ComplexReal(T(1)).Add(rj.Mul(x))
		if visit != nil {
			visit(j, r, e1, x, tj, den)
		}
		r = rj.Add(x).Div(den)
		t = tj.Mul(t).Mul(e1).Div(den)
	}
	return stackWave[T]{r, t, xi}, nil
}

func stackAmplitudes[T Float](p Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (stackWave[T], error) {
	return stackRecursion(p, ambient, layers, substrate, wavelength, angle, nil)
}

// StackReflection returns the amplitude reflection coefficient r of a coherent stack (Airy recursion), dimensionless. layers run from ambient to substrate; thickness and wavelength share a length unit; angle is radians in [0, pi/2). Errors: InvalidInputError naming ambient, layers, substrate, wavelength or angle; NoValueError if r is not finite.
func StackReflection[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error) {
	w, e := stackAmplitudes(polarization, ambient, layers, substrate, wavelength, angle)
	return checkedComplex(w.reflection, e)
}

// StackTransmission returns the amplitude transmission coefficient t of a coherent stack, dimensionless. Units as StackReflection. Errors: as StackReflection; NoValueError if t is not finite.
func StackTransmission[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (Complex[T], error) {
	w, e := stackAmplitudes(polarization, ambient, layers, substrate, wavelength, angle)
	return checkedComplex(w.transmission, e)
}

// StackReflectance returns R=|r|², dimensionless. Units as StackReflection. Errors: as StackReflection; NoValueError if R is not finite.
func StackReflectance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error) {
	w, e := stackAmplitudes(polarization, ambient, layers, substrate, wavelength, angle)
	if e != nil {
		return 0, e
	}
	return checkedValue(w.reflection.NormSqr())
}

// StackTransmittance returns T=|t|²*fs/f0, dimensionless, where light entering an absorbing substrate counts. Units as StackReflection. Errors: as StackReflection; NoValueError if the incident flux is not above 0 or T is not finite.
func StackTransmittance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error) {
	w, e := stackAmplitudes(polarization, ambient, layers, substrate, wavelength, angle)
	return powerTransmittance(polarization, w.transmission, ComplexReal(ambient), substrate, w.tangential, e)
}

// StackAbsorptance returns A=(1-R)-T, the fraction absorbed in the layers, dimensionless. Units as StackReflection. Errors: as StackTransmittance; NoValueError if A is not finite.
func StackAbsorptance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T) (T, error) {
	w, e := stackAmplitudes(polarization, ambient, layers, substrate, wavelength, angle)
	tr, e := powerTransmittance(polarization, w.transmission, ComplexReal(ambient), substrate, w.tangential, e)
	if e != nil {
		return 0, e
	}
	return checkedValue((T(1) - w.reflection.NormSqr()) - tr)
}

func stackNetFlux[T Float](p Polarization, n, q, f, b Complex[T]) T {
	waves := f.NormSqr() - b.NormSqr()
	cross := b.Mul(f.Conj()).Im
	if p == PolarizationS {
		return q.Re*waves + T(2)*(q.Im*cross)
	}
	w := n.Mul(q.Conj()).Div(n.Conj())
	return w.Re*waves - T(2)*(w.Im*cross)
}

// stackLayerState holds the quantities of one layer that the visitor collects.
type stackLayerState[T Float] struct{ carried, below, phase, top Complex[T] }

func (s *stackLayerState[T]) visitor(layer int) stackVisit[T] {
	return func(j int, g, e1, x, t, den Complex[T]) {
		if j == layer {
			s.carried, s.below, s.phase, s.top = x, g, e1, t.Div(den)
		} else if j < layer {
			s.top = s.top.Mul(t.Mul(e1).Div(den))
		}
	}
}

func checkStackLayer(layer, n int) error {
	if layer < 0 || layer >= n {
		return &InvalidInputError{Name: "layer", Reason: "must be less than the number of layers"}
	}
	return nil
}

func stackIncoming[T Float](p Polarization, ambient, xi T) (T, error) {
	incident := ComplexReal(ambient)
	f := flux(p, incident, qOf(incident, xi))
	if f <= 0 {
		return 0, &NoValueError{Reason: "no energy flux in the incident medium"}
	}
	return f, nil
}

// StackLayerAbsorptance returns A_j of layers[layer]: net normal Poynting flux at its top less that at its bottom, over the incident flux, dimensionless. Units as StackReflection; layer is zero-based. Errors: as StackAbsorptance, then InvalidInputError "layer" if layer is out of range; NoValueError if the incident flux is not above 0 or A_j is not finite.
func StackLayerAbsorptance[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, layer int) (T, error) {
	s := &stackLayerState[T]{}
	w, e := stackRecursion(polarization, ambient, layers, substrate, wavelength, angle, s.visitor(layer))
	if e != nil {
		return 0, e
	}
	if invalid := checkStackLayer(layer, len(layers)); invalid != nil {
		return 0, invalid
	}
	n := layers[layer].Index
	incoming, e := stackIncoming(polarization, ambient, w.tangential)
	if e != nil {
		return 0, e
	}
	q := qOf(n, w.tangential)
	bottom := s.top.Mul(s.phase)
	enters := stackNetFlux(polarization, n, q, s.top, s.carried.Mul(s.top)) / incoming
	leaves := stackNetFlux(polarization, n, q, bottom, s.below.Mul(bottom)) / incoming
	return checkedValue(enters - leaves)
}

// StackLayerAbsorptances writes StackLayerAbsorptance of every layer into out, bit for bit, dimensionless. Units as StackReflection. Errors: as StackAbsorptance, then InvalidInputError "out" if len(out) != len(layers); NoValueError as StackLayerAbsorptance (out may be partly written).
func StackLayerAbsorptances[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, out []T) error {
	if _, e := stackAmplitudes(polarization, ambient, layers, substrate, wavelength, angle); e != nil {
		return e
	}
	if len(out) != len(layers) {
		return &InvalidInputError{Name: "out", Reason: "must have one element for each layer"}
	}
	for j := range out {
		v, e := StackLayerAbsorptance(polarization, ambient, layers, substrate, wavelength, angle, j)
		if e != nil {
			return e
		}
		out[j] = v
	}
	return nil
}

func stackProfile[T Float](p Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, layer int, depth T) (netFlux, absorbed T, err error) {
	s := &stackLayerState[T]{}
	w, e := stackRecursion(p, ambient, layers, substrate, wavelength, angle, s.visitor(layer))
	if e != nil {
		return 0, 0, e
	}
	if invalid := checkStackLayer(layer, len(layers)); invalid != nil {
		return 0, 0, invalid
	}
	sel := layers[layer]
	if invalid := checkFinite("depth", depth); invalid != nil {
		return 0, 0, invalid
	}
	if depth < 0 || depth > sel.Thickness {
		return 0, 0, &InvalidInputError{Name: "depth", Reason: "must lie within the layer"}
	}
	incoming, e := stackIncoming(p, ambient, w.tangential)
	if e != nil {
		return 0, 0, e
	}
	n := sel.Index
	q := qOf(n, w.tangential)
	k := q.Scale((T(math.Pi) * T(2)) / wavelength)
	forward := s.top.Mul(k.Scale(depth).Cis())
	backward := s.below.Mul(s.top.Mul(s.phase)).Mul(k.Scale(sel.Thickness - depth).Cis())
	wq := q
	if p == PolarizationP {
		wq = n.Mul(q.Conj()).Div(n.Conj())
	}
	cross := backward.Mul(forward.Conj()).Re
	interference := (T(2) * T(2)) * k.Re * wq.Im * cross
	base := T(2) * k.Im * wq.Re * (forward.NormSqr() + backward.NormSqr())
	density := base + interference
	if p == PolarizationP {
		density = base - interference
	}
	return stackNetFlux(p, n, q, forward, backward) / incoming, density / incoming, nil
}

// StackFluxAt returns the net normal Poynting flux at depth in layers[layer] over the incident flux, dimensionless. depth is in the thickness unit from the layer top, in [0, thickness]. Errors: as StackLayerAbsorptance, then InvalidInputError "depth" if depth is not finite or outside the layer; NoValueError if the result is not finite.
func StackFluxAt[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, layer int, depth T) (T, error) {
	f, _, e := stackProfile(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)
	if e != nil {
		return 0, e
	}
	return checkedValue(f)
}

// StackAbsorptionDensity returns the absorbed power per length unit at depth in layers[layer], over the incident flux, in 1/(length unit). depth is measured from the layer top. Errors: as StackFluxAt.
func StackAbsorptionDensity[T Float](polarization Polarization, ambient T, layers []Layer[T], substrate Complex[T], wavelength, angle T, layer int, depth T) (T, error) {
	_, d, e := stackProfile(polarization, ambient, layers, substrate, wavelength, angle, layer, depth)
	if e != nil {
		return 0, e
	}
	return checkedValue(d)
}

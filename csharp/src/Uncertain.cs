// Overloads with Measured arguments and the Propagate methods. One pair for each function in scope of docs/uncertainty-scope.md.
using System;
namespace RiceMath.Thinfilm;

public static unsafe partial class Thinfilm
{
    /// <summary>Brewster angle with correlated inputs. Takes 2 values and 2 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 2 by 2 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_brewster_angle_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] BrewsterAnglePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("brewster_angle", 0, 0, 2, 1, values, stdDevs, correlation, new[] { "incident", "transmitted" });
    /// <summary>Brewster angle with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult BrewsterAngle(Measured incident, Measured transmitted)
    {
        Span<double> v = stackalloc double[2];
        Span<double> s = stackalloc double[2];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        UncertainResult[] r = BrewsterAnglePropagate(v, s, default);
        return r[0];
    }
    /// <summary>Critical angle with correlated inputs. Takes 2 values and 2 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 2 by 2 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_critical_angle_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] CriticalAnglePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("critical_angle", 0, 0, 2, 1, values, stdDevs, correlation, new[] { "incident", "transmitted" });
    /// <summary>Critical angle with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult CriticalAngle(Measured incident, Measured transmitted)
    {
        Span<double> v = stackalloc double[2];
        Span<double> s = stackalloc double[2];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        UncertainResult[] r = CriticalAnglePropagate(v, s, default);
        return r[0];
    }
    /// <summary>Refraction angle with correlated inputs. Takes 3 values and 3 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 3 by 3 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_refraction_angle_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] RefractionAnglePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("refraction_angle", 0, 0, 3, 1, values, stdDevs, correlation, new[] { "incident", "transmitted", "angle" });
    /// <summary>Refraction angle with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult RefractionAngle(Measured incident, Measured transmitted, Measured angle)
    {
        Span<double> v = stackalloc double[3];
        Span<double> s = stackalloc double[3];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = RefractionAnglePropagate(v, s, default);
        return r[0];
    }
    /// <summary>Normal index with correlated inputs. Takes 3 values and 3 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 3 by 3 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_normal_index_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] NormalIndexPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("normal_index", 0, 0, 3, 2, values, stdDevs, correlation, new[] { "index.re", "index.im", "tangentialIndex" });
    /// <summary>Normal index with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] NormalIndex(MeasuredComplex index, Measured tangentialIndex)
    {
        Span<double> v = stackalloc double[3];
        Span<double> s = stackalloc double[3];
        int at = 0;
        Propagation.Put(index, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        UncertainResult[] r = NormalIndexPropagate(v, s, default);
        return r;
    }
    /// <summary>Fresnel reflection with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_fresnel_reflection_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FresnelReflectionPropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("fresnel_reflection", 1, (double)(int)polarization, 5, 2, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex" });
    /// <summary>Fresnel reflection with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] FresnelReflection(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        UncertainResult[] r = FresnelReflectionPropagate(polarization, v, s, default);
        return r;
    }
    /// <summary>Fresnel transmission with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_fresnel_transmission_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FresnelTransmissionPropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("fresnel_transmission", 1, (double)(int)polarization, 5, 2, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex" });
    /// <summary>Fresnel transmission with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] FresnelTransmission(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        UncertainResult[] r = FresnelTransmissionPropagate(polarization, v, s, default);
        return r;
    }
    /// <summary>Interface reflectance with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_interface_reflectance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] InterfaceReflectancePropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("interface_reflectance", 1, (double)(int)polarization, 5, 1, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex" });
    /// <summary>Interface reflectance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult InterfaceReflectance(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        UncertainResult[] r = InterfaceReflectancePropagate(polarization, v, s, default);
        return r[0];
    }
    /// <summary>Interface transmittance with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_interface_transmittance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] InterfaceTransmittancePropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("interface_transmittance", 1, (double)(int)polarization, 5, 1, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex" });
    /// <summary>Interface transmittance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult InterfaceTransmittance(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        UncertainResult[] r = InterfaceTransmittancePropagate(polarization, v, s, default);
        return r[0];
    }
    /// <summary>Film reflection with correlated inputs. Takes 8 values and 8 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 8 by 8 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_film_reflection_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmReflectionPropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("film_reflection", 1, (double)(int)polarization, 8, 2, values, stdDevs, correlation, new[] { "ambient", "film.index.re", "film.index.im", "film.thickness", "substrate.re", "substrate.im", "wavelength", "angle" });
    /// <summary>Film reflection with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmReflection(Polarization polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle)
    {
        Span<double> v = stackalloc double[8];
        Span<double> s = stackalloc double[8];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(film, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = FilmReflectionPropagate(polarization, v, s, default);
        return r;
    }
    /// <summary>Film transmission with correlated inputs. Takes 8 values and 8 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 8 by 8 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_film_transmission_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmTransmissionPropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("film_transmission", 1, (double)(int)polarization, 8, 2, values, stdDevs, correlation, new[] { "ambient", "film.index.re", "film.index.im", "film.thickness", "substrate.re", "substrate.im", "wavelength", "angle" });
    /// <summary>Film transmission with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmTransmission(Polarization polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle)
    {
        Span<double> v = stackalloc double[8];
        Span<double> s = stackalloc double[8];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(film, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = FilmTransmissionPropagate(polarization, v, s, default);
        return r;
    }
    /// <summary>Film reflectance with correlated inputs. Takes 8 values and 8 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 8 by 8 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_film_reflectance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmReflectancePropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("film_reflectance", 1, (double)(int)polarization, 8, 1, values, stdDevs, correlation, new[] { "ambient", "film.index.re", "film.index.im", "film.thickness", "substrate.re", "substrate.im", "wavelength", "angle" });
    /// <summary>Film reflectance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult FilmReflectance(Polarization polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle)
    {
        Span<double> v = stackalloc double[8];
        Span<double> s = stackalloc double[8];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(film, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = FilmReflectancePropagate(polarization, v, s, default);
        return r[0];
    }
    /// <summary>Film transmittance with correlated inputs. Takes 8 values and 8 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 8 by 8 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_film_transmittance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmTransmittancePropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("film_transmittance", 1, (double)(int)polarization, 8, 1, values, stdDevs, correlation, new[] { "ambient", "film.index.re", "film.index.im", "film.thickness", "substrate.re", "substrate.im", "wavelength", "angle" });
    /// <summary>Film transmittance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult FilmTransmittance(Polarization polarization, Measured ambient, MeasuredLayer film, MeasuredComplex substrate, Measured wavelength, Measured angle)
    {
        Span<double> v = stackalloc double[8];
        Span<double> s = stackalloc double[8];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(film, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = FilmTransmittancePropagate(polarization, v, s, default);
        return r[0];
    }
    /// <summary>Internal transmittance with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_internal_transmittance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] InternalTransmittancePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("internal_transmittance", 0, 0, 5, 1, values, stdDevs, correlation, new[] { "layer.index.re", "layer.index.im", "layer.thickness", "tangentialIndex", "wavelength" });
    /// <summary>Internal transmittance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult InternalTransmittance(MeasuredLayer layer, Measured tangentialIndex, Measured wavelength)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(layer, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        UncertainResult[] r = InternalTransmittancePropagate(v, s, default);
        return r[0];
    }
    /// <summary>Cascade reflectance with correlated inputs. Takes 6 values and 6 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 6 by 6 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_cascade_reflectance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] CascadeReflectancePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("cascade_reflectance", 0, 0, 6, 1, values, stdDevs, correlation, new[] { "frontReflectance", "frontTransmittance", "frontReflectanceBack", "frontTransmittanceBack", "backReflectance", "internalTransmittance" });
    /// <summary>Cascade reflectance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult CascadeReflectance(Measured frontReflectance, Measured frontTransmittance, Measured frontReflectanceBack, Measured frontTransmittanceBack, Measured backReflectance, Measured internalTransmittance)
    {
        Span<double> v = stackalloc double[6];
        Span<double> s = stackalloc double[6];
        int at = 0;
        Propagation.Put(frontReflectance, v, s, ref at);
        Propagation.Put(frontTransmittance, v, s, ref at);
        Propagation.Put(frontReflectanceBack, v, s, ref at);
        Propagation.Put(frontTransmittanceBack, v, s, ref at);
        Propagation.Put(backReflectance, v, s, ref at);
        Propagation.Put(internalTransmittance, v, s, ref at);
        UncertainResult[] r = CascadeReflectancePropagate(v, s, default);
        return r[0];
    }
    /// <summary>Cascade transmittance with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_cascade_transmittance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] CascadeTransmittancePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("cascade_transmittance", 0, 0, 5, 1, values, stdDevs, correlation, new[] { "frontTransmittance", "frontReflectanceBack", "backReflectance", "backTransmittance", "internalTransmittance" });
    /// <summary>Cascade transmittance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult CascadeTransmittance(Measured frontTransmittance, Measured frontReflectanceBack, Measured backReflectance, Measured backTransmittance, Measured internalTransmittance)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(frontTransmittance, v, s, ref at);
        Propagation.Put(frontReflectanceBack, v, s, ref at);
        Propagation.Put(backReflectance, v, s, ref at);
        Propagation.Put(backTransmittance, v, s, ref at);
        Propagation.Put(internalTransmittance, v, s, ref at);
        UncertainResult[] r = CascadeTransmittancePropagate(v, s, default);
        return r[0];
    }
    /// <summary>Slab reflectance with correlated inputs. Takes 7 values and 7 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 7 by 7 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_slab_reflectance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] SlabReflectancePropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("slab_reflectance", 1, (double)(int)polarization, 7, 1, values, stdDevs, correlation, new[] { "ambient", "slab.index.re", "slab.index.im", "slab.thickness", "exit", "wavelength", "angle" });
    /// <summary>Slab reflectance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult SlabReflectance(Polarization polarization, Measured ambient, MeasuredLayer slab, Measured exit, Measured wavelength, Measured angle)
    {
        Span<double> v = stackalloc double[7];
        Span<double> s = stackalloc double[7];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(slab, v, s, ref at);
        Propagation.Put(exit, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = SlabReflectancePropagate(polarization, v, s, default);
        return r[0];
    }
    /// <summary>Slab transmittance with correlated inputs. Takes 7 values and 7 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 7 by 7 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_slab_transmittance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] SlabTransmittancePropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("slab_transmittance", 1, (double)(int)polarization, 7, 1, values, stdDevs, correlation, new[] { "ambient", "slab.index.re", "slab.index.im", "slab.thickness", "exit", "wavelength", "angle" });
    /// <summary>Slab transmittance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult SlabTransmittance(Polarization polarization, Measured ambient, MeasuredLayer slab, Measured exit, Measured wavelength, Measured angle)
    {
        Span<double> v = stackalloc double[7];
        Span<double> s = stackalloc double[7];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(slab, v, s, ref at);
        Propagation.Put(exit, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = SlabTransmittancePropagate(polarization, v, s, default);
        return r[0];
    }
    /// <summary>Pseudo dielectric with correlated inputs. Takes 6 values and 6 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 6 by 6 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_pseudo_dielectric_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] PseudoDielectricPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("pseudo_dielectric", 0, 0, 6, 2, values, stdDevs, correlation, new[] { "rP.re", "rP.im", "rS.re", "rS.im", "ambient", "angle" });
    /// <summary>Pseudo dielectric with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] PseudoDielectric(MeasuredComplex rP, MeasuredComplex rS, Measured ambient, Measured angle)
    {
        Span<double> v = stackalloc double[6];
        Span<double> s = stackalloc double[6];
        int at = 0;
        Propagation.Put(rP, v, s, ref at);
        Propagation.Put(rS, v, s, ref at);
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = PseudoDielectricPropagate(v, s, default);
        return r;
    }
    /// <summary>Quarter wave thickness with correlated inputs. Takes 3 values and 3 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 3 by 3 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_quarter_wave_thickness_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] QuarterWaveThicknessPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("quarter_wave_thickness", 0, 0, 3, 1, values, stdDevs, correlation, new[] { "index", "wavelength", "tangentialIndex" });
    /// <summary>Quarter wave thickness with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult QuarterWaveThickness(Measured index, Measured wavelength, Measured tangentialIndex)
    {
        Span<double> v = stackalloc double[3];
        Span<double> s = stackalloc double[3];
        int at = 0;
        Propagation.Put(index, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        UncertainResult[] r = QuarterWaveThicknessPropagate(v, s, default);
        return r[0];
    }
    /// <summary>Bragg reflectance with correlated inputs. Takes 4 values and 4 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 4 by 4 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_bragg_reflectance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] BraggReflectancePropagate(uint pairs, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("bragg_reflectance", 2, (double)pairs, 4, 1, values, stdDevs, correlation, new[] { "high", "low", "ambient", "substrate" });
    /// <summary>Bragg reflectance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult BraggReflectance(Measured high, Measured low, uint pairs, Measured ambient, Measured substrate)
    {
        Span<double> v = stackalloc double[4];
        Span<double> s = stackalloc double[4];
        int at = 0;
        Propagation.Put(high, v, s, ref at);
        Propagation.Put(low, v, s, ref at);
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        UncertainResult[] r = BraggReflectancePropagate(pairs, v, s, default);
        return r[0];
    }
    /// <summary>Bragg bandwidth with correlated inputs. Takes 2 values and 2 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 2 by 2 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_bragg_bandwidth_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] BraggBandwidthPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("bragg_bandwidth", 0, 0, 2, 1, values, stdDevs, correlation, new[] { "high", "low" });
    /// <summary>Bragg bandwidth with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult BraggBandwidth(Measured high, Measured low)
    {
        Span<double> v = stackalloc double[2];
        Span<double> s = stackalloc double[2];
        int at = 0;
        Propagation.Put(high, v, s, ref at);
        Propagation.Put(low, v, s, ref at);
        UncertainResult[] r = BraggBandwidthPropagate(v, s, default);
        return r[0];
    }
    /// <summary>Ellipsometric angles with correlated inputs. Takes 4 values and 4 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 4 by 4 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_ellipsometric_angles_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] EllipsometricAnglesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("ellipsometric_angles", 0, 0, 4, 2, values, stdDevs, correlation, new[] { "rP.re", "rP.im", "rS.re", "rS.im" });
    /// <summary>Ellipsometric angles with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] EllipsometricAngles(MeasuredComplex rP, MeasuredComplex rS)
    {
        Span<double> v = stackalloc double[4];
        Span<double> s = stackalloc double[4];
        int at = 0;
        Propagation.Put(rP, v, s, ref at);
        Propagation.Put(rS, v, s, ref at);
        UncertainResult[] r = EllipsometricAnglesPropagate(v, s, default);
        return r;
    }
    /// <summary>Rough reflection with correlated inputs. Takes 7 values and 7 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 7 by 7 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_rough_reflection_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] RoughReflectionPropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("rough_reflection", 1, (double)(int)polarization, 7, 2, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex", "wavelength", "roughness" });
    /// <summary>Rough reflection with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] RoughReflection(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness)
    {
        Span<double> v = stackalloc double[7];
        Span<double> s = stackalloc double[7];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(roughness, v, s, ref at);
        UncertainResult[] r = RoughReflectionPropagate(polarization, v, s, default);
        return r;
    }
    /// <summary>Debye waller reflection with correlated inputs. Takes 7 values and 7 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 7 by 7 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_debye_waller_reflection_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] DebyeWallerReflectionPropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("debye_waller_reflection", 1, (double)(int)polarization, 7, 2, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex", "wavelength", "roughness" });
    /// <summary>Debye waller reflection with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] DebyeWallerReflection(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness)
    {
        Span<double> v = stackalloc double[7];
        Span<double> s = stackalloc double[7];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(roughness, v, s, ref at);
        UncertainResult[] r = DebyeWallerReflectionPropagate(polarization, v, s, default);
        return r;
    }
    /// <summary>Rough transmission with correlated inputs. Takes 7 values and 7 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 7 by 7 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_rough_transmission_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] RoughTransmissionPropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("rough_transmission", 1, (double)(int)polarization, 7, 2, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex", "wavelength", "roughness" });
    /// <summary>Rough transmission with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] RoughTransmission(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness)
    {
        Span<double> v = stackalloc double[7];
        Span<double> s = stackalloc double[7];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(roughness, v, s, ref at);
        UncertainResult[] r = RoughTransmissionPropagate(polarization, v, s, default);
        return r;
    }
    /// <summary>Rough interface reflectance with correlated inputs. Takes 7 values and 7 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 7 by 7 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_rough_interface_reflectance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] RoughInterfaceReflectancePropagate(Polarization polarization, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("rough_interface_reflectance", 1, (double)(int)polarization, 7, 1, values, stdDevs, correlation, new[] { "incident.re", "incident.im", "transmitted.re", "transmitted.im", "tangentialIndex", "wavelength", "roughness" });
    /// <summary>Rough interface reflectance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult RoughInterfaceReflectance(Polarization polarization, MeasuredComplex incident, MeasuredComplex transmitted, Measured tangentialIndex, Measured wavelength, Measured roughness)
    {
        Span<double> v = stackalloc double[7];
        Span<double> s = stackalloc double[7];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(tangentialIndex, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(roughness, v, s, ref at);
        UncertainResult[] r = RoughInterfaceReflectancePropagate(polarization, v, s, default);
        return r[0];
    }
    /// <summary>Film phase thickness with correlated inputs. Takes 6 values and 6 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 6 by 6 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_film_phase_thickness_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmPhaseThicknessPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("film_phase_thickness", 0, 0, 6, 2, values, stdDevs, correlation, new[] { "ambient", "film.index.re", "film.index.im", "film.thickness", "wavelength", "angle" });
    /// <summary>Film phase thickness with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmPhaseThickness(Measured ambient, MeasuredLayer film, Measured wavelength, Measured angle)
    {
        Span<double> v = stackalloc double[6];
        Span<double> s = stackalloc double[6];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(film, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = FilmPhaseThicknessPropagate(v, s, default);
        return r;
    }
    /// <summary>Film extremum wavelength with correlated inputs. Takes 4 values and 4 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 4 by 4 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_film_extremum_wavelength_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmExtremumWavelengthPropagate(double order, ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("film_extremum_wavelength", 3, (double)order, 4, 1, values, stdDevs, correlation, new[] { "ambient", "filmIndex", "thickness", "angle" });
    /// <summary>Film extremum wavelength with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult FilmExtremumWavelength(Measured ambient, Measured filmIndex, Measured thickness, Measured angle, double order)
    {
        Span<double> v = stackalloc double[4];
        Span<double> s = stackalloc double[4];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(filmIndex, v, s, ref at);
        Propagation.Put(thickness, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = FilmExtremumWavelengthPropagate(order, v, s, default);
        return r[0];
    }
    /// <summary>Film thickness from fringes with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_film_thickness_from_fringes_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] FilmThicknessFromFringesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("film_thickness_from_fringes", 0, 0, 5, 1, values, stdDevs, correlation, new[] { "ambient", "filmIndex", "angle", "wavelength1", "wavelength2" });
    /// <summary>Film thickness from fringes with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult FilmThicknessFromFringes(Measured ambient, Measured filmIndex, Measured angle, Measured wavelength1, Measured wavelength2)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(filmIndex, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        Propagation.Put(wavelength1, v, s, ref at);
        Propagation.Put(wavelength2, v, s, ref at);
        UncertainResult[] r = FilmThicknessFromFringesPropagate(v, s, default);
        return r[0];
    }
    /// <summary>Ideal ar index with correlated inputs. Takes 2 values and 2 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 2 by 2 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_ideal_ar_index_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] IdealArIndexPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("ideal_ar_index", 0, 0, 2, 1, values, stdDevs, correlation, new[] { "ambient", "substrate" });
    /// <summary>Ideal ar index with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult IdealArIndex(Measured ambient, Measured substrate)
    {
        Span<double> v = stackalloc double[2];
        Span<double> s = stackalloc double[2];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        UncertainResult[] r = IdealArIndexPropagate(v, s, default);
        return r[0];
    }
    /// <summary>Quarter wave ar reflectance with correlated inputs. Takes 3 values and 3 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 3 by 3 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_quarter_wave_ar_reflectance_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] QuarterWaveArReflectancePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("quarter_wave_ar_reflectance", 0, 0, 3, 1, values, stdDevs, correlation, new[] { "ambient", "film", "substrate" });
    /// <summary>Quarter wave ar reflectance with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult QuarterWaveArReflectance(Measured ambient, Measured film, Measured substrate)
    {
        Span<double> v = stackalloc double[3];
        Span<double> s = stackalloc double[3];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(film, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        UncertainResult[] r = QuarterWaveArReflectancePropagate(v, s, default);
        return r[0];
    }
    /// <summary>V coat thicknesses with correlated inputs. Takes 5 values and 5 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 5 by 5 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_v_coat_thicknesses_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] VCoatThicknessesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("v_coat_thicknesses", 0, 0, 5, 2, values, stdDevs, correlation, new[] { "ambient", "outer", "inner", "substrate", "wavelength" });
    /// <summary>V coat thicknesses with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] VCoatThicknesses(Measured ambient, Measured outer, Measured inner, Measured substrate, Measured wavelength)
    {
        Span<double> v = stackalloc double[5];
        Span<double> s = stackalloc double[5];
        int at = 0;
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(outer, v, s, ref at);
        Propagation.Put(inner, v, s, ref at);
        Propagation.Put(substrate, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        UncertainResult[] r = VCoatThicknessesPropagate(v, s, default);
        return r;
    }
    /// <summary>Rho from angles with correlated inputs. Takes 2 values and 2 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 2 by 2 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_rho_from_angles_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] RhoFromAnglesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("rho_from_angles", 0, 0, 2, 2, values, stdDevs, correlation, new[] { "psi", "delta" });
    /// <summary>Rho from angles with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] RhoFromAngles(Measured psi, Measured delta)
    {
        Span<double> v = stackalloc double[2];
        Span<double> s = stackalloc double[2];
        int at = 0;
        Propagation.Put(psi, v, s, ref at);
        Propagation.Put(delta, v, s, ref at);
        UncertainResult[] r = RhoFromAnglesPropagate(v, s, default);
        return r;
    }
    /// <summary>Ellipsometric nsc with correlated inputs. Takes 2 values and 2 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 2 by 2 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_ellipsometric_nsc_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] EllipsometricNscPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("ellipsometric_nsc", 0, 0, 2, 3, values, stdDevs, correlation, new[] { "psi", "delta" });
    /// <summary>Ellipsometric nsc with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] EllipsometricNsc(Measured psi, Measured delta)
    {
        Span<double> v = stackalloc double[2];
        Span<double> s = stackalloc double[2];
        int at = 0;
        Propagation.Put(psi, v, s, ref at);
        Propagation.Put(delta, v, s, ref at);
        UncertainResult[] r = EllipsometricNscPropagate(v, s, default);
        return r;
    }
    /// <summary>Pseudo dielectric from angles with correlated inputs. Takes 4 values and 4 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 4 by 4 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_pseudo_dielectric_from_angles_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] PseudoDielectricFromAnglesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("pseudo_dielectric_from_angles", 0, 0, 4, 2, values, stdDevs, correlation, new[] { "psi", "delta", "ambient", "angle" });
    /// <summary>Pseudo dielectric from angles with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] PseudoDielectricFromAngles(Measured psi, Measured delta, Measured ambient, Measured angle)
    {
        Span<double> v = stackalloc double[4];
        Span<double> s = stackalloc double[4];
        int at = 0;
        Propagation.Put(psi, v, s, ref at);
        Propagation.Put(delta, v, s, ref at);
        Propagation.Put(ambient, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = PseudoDielectricFromAnglesPropagate(v, s, default);
        return r;
    }
    /// <summary>Tir phase shifts with correlated inputs. Takes 3 values and 3 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 3 by 3 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_tir_phase_shifts_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] TirPhaseShiftsPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("tir_phase_shifts", 0, 0, 3, 2, values, stdDevs, correlation, new[] { "incident", "transmitted", "angle" });
    /// <summary>Tir phase shifts with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>One result for each output with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult[] TirPhaseShifts(Measured incident, Measured transmitted, Measured angle)
    {
        Span<double> v = stackalloc double[3];
        Span<double> s = stackalloc double[3];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = TirPhaseShiftsPropagate(v, s, default);
        return r;
    }
    /// <summary>Tir phase difference with correlated inputs. Takes 3 values and 3 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 3 by 3 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_tir_phase_difference_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] TirPhaseDifferencePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("tir_phase_difference", 0, 0, 3, 1, values, stdDevs, correlation, new[] { "incident", "transmitted", "angle" });
    /// <summary>Tir phase difference with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult TirPhaseDifference(Measured incident, Measured transmitted, Measured angle)
    {
        Span<double> v = stackalloc double[3];
        Span<double> s = stackalloc double[3];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        UncertainResult[] r = TirPhaseDifferencePropagate(v, s, default);
        return r[0];
    }
    /// <summary>Penetration depth with correlated inputs. Takes 4 values and 4 standard deviations in the order of the plain call (a complex number is re then im, a layer is index re, index im, thickness) and a correlation matrix of 4 by 4 (row-major) or an empty span for independent inputs. Calls the C function rm_thinfilm_penetration_depth_propagate.</summary>
    /// <returns>One result for each output.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation or the correlation is not valid, or no output is available.</exception>
    public static UncertainResult[] PenetrationDepthPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, ReadOnlySpan<double> correlation)
        => Propagation.Run("penetration_depth", 0, 0, 4, 1, values, stdDevs, correlation, new[] { "incident", "transmitted", "angle", "wavelength" });
    /// <summary>Penetration depth with measured inputs. The value has the bits of the plain call. A warning names an input whose interval of 2 standard deviations leaves its range or reaches a seam.</summary>
    /// <returns>The result with the gradient.</returns>
    /// <exception cref="ThinfilmException">An input is out of range, a standard deviation is not valid, or no output is available.</exception>
    public static UncertainResult PenetrationDepth(Measured incident, Measured transmitted, Measured angle, Measured wavelength)
    {
        Span<double> v = stackalloc double[4];
        Span<double> s = stackalloc double[4];
        int at = 0;
        Propagation.Put(incident, v, s, ref at);
        Propagation.Put(transmitted, v, s, ref at);
        Propagation.Put(angle, v, s, ref at);
        Propagation.Put(wavelength, v, s, ref at);
        UncertainResult[] r = PenetrationDepthPropagate(v, s, default);
        return r[0];
    }
}

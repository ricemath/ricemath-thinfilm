function [out, err] = v_coat_thicknesses(varargin)
% V_COAT_THICKNESSES Thin-film C library binding.
% Usage: out = ricemath.thinfilm.v_coat_thicknesses(ambient, outer, inner, substrate, wavelength).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   outer: 1; polarization 0=S, 1=P; struct fields as in C.
%   inner: 1; polarization 0=S, 1=P; struct fields as in C.
%   substrate: 1; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('v_coat_thicknesses', {'1', '1', '1', '1', '1'}, 'real', varargin, nargout, {'ambient', 'outer', 'inner', 'substrate', 'wavelength'});
end

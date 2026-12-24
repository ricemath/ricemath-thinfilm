function [out, err] = internal_transmittance(varargin)
% INTERNAL_TRANSMITTANCE Thin-film C library binding.
% Usage: out = ricemath.thinfilm.internal_transmittance(layer, tangential_index, wavelength).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   layer: layer; polarization 0=S, 1=P; struct fields as in C.
%   tangential_index: 1; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('internal_transmittance', {'layer', '1', '1'}, 'real', varargin, nargout, {'layer', 'tangential_index', 'wavelength'});
end

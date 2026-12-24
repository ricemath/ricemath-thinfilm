function [out, err] = quarter_wave_thickness(varargin)
% QUARTER_WAVE_THICKNESS Thin-film C library binding.
% Usage: out = ricemath.thinfilm.quarter_wave_thickness(index, wavelength, tangential_index).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   index: 1; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
%   tangential_index: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('quarter_wave_thickness', {'1', '1', '1'}, 'real', varargin, nargout, {'index', 'wavelength', 'tangential_index'});
end

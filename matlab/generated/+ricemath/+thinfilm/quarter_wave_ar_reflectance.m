function [out, err] = quarter_wave_ar_reflectance(varargin)
% QUARTER_WAVE_AR_REFLECTANCE Thin-film C library binding.
% Usage: out = ricemath.thinfilm.quarter_wave_ar_reflectance(ambient, film, substrate).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   film: 1; polarization 0=S, 1=P; struct fields as in C.
%   substrate: 1; polarization 0=S, 1=P; struct fields as in C.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('quarter_wave_ar_reflectance', {'1', '1', '1'}, 'real', varargin, nargout, {'ambient', 'film', 'substrate'});
end

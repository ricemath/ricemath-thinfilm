function [out, err] = stack_absorption_density(varargin)
% STACK_ABSORPTION_DENSITY Thin-film C library binding.
% Usage: out = ricemath.thinfilm.stack_absorption_density(polarization, ambient, layers, substrate, wavelength, angle, layer, depth).
% Inputs: angles in radians; lengths in one caller unit; indices dimensionless.
%   polarization: 1; polarization 0=S, 1=P; struct fields as in C.
%   ambient: 1; polarization 0=S, 1=P; struct fields as in C.
%   layers: layers; polarization 0=S, 1=P; struct fields as in C.
%   substrate: complex; polarization 0=S, 1=P; struct fields as in C.
%   wavelength: 1; polarization 0=S, 1=P; struct fields as in C.
%   angle: 1; polarization 0=S, 1=P; struct fields as in C.
%   layer: 1; polarization 0=S, 1=P; struct fields as in C.
%   depth: 1; polarization 0=S, 1=P; struct fields as in C.
% Slices: real vectors; layers has vector index.re, index.im and thickness.
% Slice lengths must match; other inputs are scalars; buffers return columns.
% Outputs: real array, complex struct (re, im), or fixed component array.
% Errors: ricemath:thinfilm:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_thinfilm_call('stack_absorption_density', {'1', '1', 'layers', 'complex', '1', '1', '1', '1'}, 'slice_real', varargin, nargout, {'polarization', 'ambient', 'layers', 'substrate', 'wavelength', 'angle', 'layer', 'depth'});
end

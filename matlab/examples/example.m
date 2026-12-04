% Thin-film optics in nanometres and radians.
% Copyright (c) 2026 Kevin J. Rice
angle = ricemath.thinfilm.brewster_angle(1, 1.5);
fprintf('Brewster: %.12g rad\n', angle);
thickness = ricemath.thinfilm.quarter_wave_thickness(1.38, 550, 0);
fprintf('Quarter wave: %.12g nm\n', thickness);
film = struct('index', struct('re', 1.38, 'im', 0), 'thickness', thickness);
substrate = struct('re', 1.5, 'im', 0);
reflectance = ricemath.thinfilm.film_reflectance(0, 1, film, substrate, 550, 0);
fprintf('Film S: %.12g\n', reflectance);
xy = ricemath.thinfilm.chromaticity([95 100 109]);
fprintf('Chromaticity: %.12g %.12g\n', xy(1), xy(2));
[result, err] = ricemath.thinfilm.critical_angle(1, 1.5);
fprintf('Critical: %.12g %s\n', err.status, err.message);

<h1 align="center">Scilab - Numerical Computation and Simulation Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ea580c?style=flat" alt="Version 2026"></p>

<p align="center"><i>Scilab - numerical computation, simulation, matrix scripting, data analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Scilab on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://andreevvarun2003.github.io/scilab/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Scilab

Scilab is open source numerical computation software from Scilab Enterprises (now maintained by the Scilab community under ESI Group stewardship). Engineers and scientists use its matrix-based scripting language to model systems, run simulations, and analyze data on Windows.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core x86-64 |
| RAM | 4 GB | 8 GB or more |
| GPU | Any DirectX 9 capable adapter | Dedicated GPU for 3D plots |
| Storage | 1.5 GB free space | 5 GB free space |
| Java | JRE 8 bundled with installer | JRE 11 or later |

## Recipes

### Recipe 1: Run your first matrix calculation in the console

Get a feel for Scilab's matrix-first syntax and see results immediately.

1. Launch Scilab from the Start menu and wait for the console window.
2. Type `A = [1 2 3; 4 5 6; 7 8 10]` and press Enter.
3. Type `inv(A)` and press Enter to invert the matrix.
4. Type `det(A)` and confirm the determinant matches your expectation.

**Gotcha:** A singular or near-singular matrix returns warnings instead of errors, so check the determinant before trusting the inverse.

### Recipe 2: Plot a function and export it as PNG

Create a quick 2D plot and save it for a report.

1. In the console, define a range: `x = linspace(0, 2*%pi, 200);`.
2. Evaluate the function: `y = sin(x) .* exp(-x/5);`.
3. Run `plot(x, y)` to open the graphics window.
4. Use **File > Export to** in the graphics window, choose PNG, and save.

**Gotcha:** Always use the element-wise `.` operator before `*`, `/`, or `^` when working with vectors, or Scilab attempts matrix algebra.

### Recipe 3: Build and open a Simulink-style block diagram in Xcos

Model a dynamic system visually with Xcos instead of hand-coding equations.

1. From the Scilab console toolbar, click the **Xcos** icon or run `xcos`.
2. Drag a **STEP** block, a **CLOCK_c** block, and a **CSCOPE** block onto the palette.
3. Connect the STEP output to the CSCOPE input and wire the clock.
4. Click **Simulation > Start** and read the scope trace.

**Gotcha:** Unsaved `.xcos` diagrams lose block connections on crash, so save the diagram before starting a long simulation.

### Recipe 4: Import a CSV data file and compute column statistics

Load measurement data and get summary values without leaving the console.

1. Place your file, for example `sensor.csv`, in the Scilab working directory.
2. Run `data = csvRead("sensor.csv");` to load it as a matrix.
3. Compute `mean(data(:,2))` and `stdev(data(:,2))` for the second column.
4. Plot the column with `plot(data(:,1), data(:,2))`.

**Gotcha:** `csvRead` expects numeric fields by default and will fail on text headers, so strip the header row or pass the correct delimiter and separator arguments.

### Recipe 5: Compile a reusable function into a library

Turn repeated console commands into a callable function file.

1. Open **Applications > SciNotes** from the console menu.
2. Write `function y = myfilt(x)`, then `y = x - mean(x);`, then `endfunction`.
3. Save the file as `myfilt.sci` in a folder on your path.
4. In the console, run `exec("myfilt.sci")` then call `myfilt(rand(10,1))`.

**Gotcha:** A function is unavailable until its `.sci` file is executed in the session or loaded via `genlib`, so add the folder with `addpath` if calls fail.

### Recipe 6: Generate an executable from a script

Package a working script so it runs without opening the Scilab console.

1. Confirm your script is wrapped as a single function in a `.sci` file.
2. In the console, run `tbx_build_loader` style steps or use **Applications > Module Manager** guidance for your version.
3. Call `ilib_build` with your function name, source file, and output name.
4. Run the generated `.exe` from a command prompt to confirm output.

**Gotcha:** The generated executable still requires the matching Scilab runtime DLLs on `PATH`, so test it on a clean machine before distributing.

## FAQ

### How do I change the default working directory in Scilab?

Edit the `scilab.ini` startup file in your user profile or set the directory via **Preferences > General > Initial working directory**, then restart the console.

### Can Scilab read MATLAB .mat files?

Yes, use `loadmatfile("file.mat")` to import variables from MAT v5 files, though some struct and object types are not fully supported.

### Why does my plot window show a blank white canvas?

The default graphics renderer may not match your GPU driver. Switch to software rendering under **Preferences > Graphics** or set the `JAVA` options in `scilab.ini`.

### How do I install an ATOMS toolbox offline?

Download the toolbox archive, then run `atomsInstall("path\to\archive")` from the console instead of using the online module manager.
​
## Notes
​
Scilab is a registered trademark of Scilab Enterprises, now developed and distributed by the Scilab community under ESI Group. Windows, DirectX, and Java are trademarks of their respective owners. Feature availability and installer behavior differ between Scilab release branches.

<!-- m:2eeeb4237f -->


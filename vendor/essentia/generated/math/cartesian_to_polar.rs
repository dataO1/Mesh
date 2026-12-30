/// This algorithm converts an array of complex numbers from cartesian to polar
/// form. It uses the Euler formula:
///   z = x + i*y = |z|(cos(α) + i sin(α))
///  where x = Real part, y = Imaginary part,
///  and |z| = modulus = magnitude, α = phase in (-pi,pi]
///
/// It returns the magnitude and the phase as 2 separate vectors.
///
/// References:
///   [1] Polar Coordinates -- from Wolfram MathWorld,
///   http://mathworld.wolfram.com/PolarCoordinates.html
///
///   [2] Polar coordinate system - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Polar_coordinates
#[allow(dead_code)]
pub struct CartesianToPolar<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> CartesianToPolar<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        CartesianToPolar<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(CartesianToPolar {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> CartesianToPolar<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `complex`: the complex input vector
    pub fn compute(
        &mut self,
        complex: impl crate::data::TryIntoDataContainer<crate::phantom::VectorComplex>,
    ) -> Result<CartesianToPolarResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("complex", complex)?;
        Ok(CartesianToPolarResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for CartesianToPolar<'a, crate::Initialized> {
    type Output = CartesianToPolar<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("CartesianToPolar")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct CartesianToPolarResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> CartesianToPolarResult<'algorithm, 'result> {
    /// Get the `magnitude` output from the computation result.
    ///
    /// # Description
    ///
    /// the magnitude vector
    pub fn magnitude(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("magnitude")?)
    }
    /// Get the `phase` output from the computation result.
    ///
    /// # Description
    ///
    /// the phase vector
    pub fn phase(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("phase")?)
    }
}

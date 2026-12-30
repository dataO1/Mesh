/// This algorithm converts an array of complex numbers from polar to cartesian
/// form. It uses the Euler formula:
///   z = x + i*y = |z|(cos(α) + i sin(α))
///  where x = Real part, y = Imaginary part,
///  and |z| = modulus = magnitude, α = phase
///
/// An exception is thrown if the size of the magnitude vector does not match the
/// size of the phase vector.
///
/// References:
///   [1] Polar coordinate system - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Polar_coordinates
#[allow(dead_code)]
pub struct PolarToCartesian<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> PolarToCartesian<'a, crate::Initialized> {
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        PolarToCartesian<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(PolarToCartesian {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> PolarToCartesian<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `phase`: the phase vector
    /// * `magnitude`: the magnitude vector
    pub fn compute(
        &mut self,
        phase: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
        magnitude: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<PolarToCartesianResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("phase", phase)?;
        self.algorithm.set_input("magnitude", magnitude)?;
        Ok(PolarToCartesianResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a>
for PolarToCartesian<'a, crate::Initialized> {
    type Output = PolarToCartesian<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PolarToCartesian")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PolarToCartesianResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PolarToCartesianResult<'algorithm, 'result> {
    /// Get the `complex` output from the computation result.
    ///
    /// # Description
    ///
    /// the resulting complex vector
    pub fn complex(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorComplex>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("complex")?)
    }
}

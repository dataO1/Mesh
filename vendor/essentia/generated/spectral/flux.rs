/// This algorithm computes the spectral flux of a spectrum. Flux is defined as the
/// L2-norm [1] or L1-norm [2] of the difference between two consecutive frames of
/// the magnitude spectrum. The frames have to be of the same size in order to yield
/// a meaningful result. The default L2-norm is used more commonly.
///
/// An exception is thrown if the size of the input spectrum does not equal the
/// previous input spectrum's size.
///
/// References:
///   [1] Tzanetakis, G., Cook, P., "Multifeature Audio Segmentation for
///   Browsing and Annotation", Proceedings of the 1999 IEEE Workshop on
///   Applications of Signal Processing to Audio and Acoustics, New Paltz,
///   NY, USA, 1999, W99 1-4
///
///   [2] S. Dixon, "Onset detection revisited", in International Conference on
///   Digital Audio Effects (DAFx'06), 2006, vol. 120, pp. 133-137.
///
///   [3] http://en.wikipedia.org/wiki/Spectral_flux
#[allow(dead_code)]
pub struct Flux<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Flux<'a, crate::Initialized> {
    /// Sets the `halfRectify` parameter.
    ///
    /// half-rectify the differences in each spectrum bin
    pub fn half_rectify(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("halfRectify", value)?;
        Ok(self)
    }
    /// Sets the `norm` parameter.
    ///
    /// the norm to use for difference computation
    pub fn norm(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("norm", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Flux<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Flux {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Flux<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `spectrum`: the input spectrum
    pub fn compute(
        &mut self,
        spectrum: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<FluxResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("spectrum", spectrum)?;
        Ok(FluxResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Flux<'a, crate::Initialized> {
    type Output = Flux<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Flux")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct FluxResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> FluxResult<'algorithm, 'result> {
    /// Get the `flux` output from the computation result.
    ///
    /// # Description
    ///
    /// the spectral flux of the input spectrum
    pub fn flux(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Float>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("flux")?)
    }
}

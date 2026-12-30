/// This algorithm scales the audio by the specified factor using clipping if
/// required.
#[allow(dead_code)]
pub struct Scale<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Scale<'a, crate::Initialized> {
    /// Sets the `maxAbsValue` parameter.
    ///
    /// the maximum value above which to apply clipping
    pub fn max_abs_value(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("maxAbsValue", value)?;
        Ok(self)
    }
    /// Sets the `clipping` parameter.
    ///
    /// boolean flag whether to apply clipping or not
    pub fn clipping(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Bool>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("clipping", value)?;
        Ok(self)
    }
    /// Sets the `factor` parameter.
    ///
    /// the multiplication factor by which the audio will be scaled
    pub fn factor(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Float>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("factor", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Scale<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Scale {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Scale<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `signal`: the input audio signal
    pub fn compute(
        &mut self,
        signal: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ScaleResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("signal", signal)?;
        Ok(ScaleResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Scale<'a, crate::Initialized> {
    type Output = Scale<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Scale")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ScaleResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ScaleResult<'algorithm, 'result> {
    /// Get the `signal` output from the computation result.
    ///
    /// # Description
    ///
    /// the output audio signal
    pub fn signal(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("signal")?)
    }
}

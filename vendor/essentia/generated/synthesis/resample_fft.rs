/// This algorithm resamples a sequence using FFT/IFFT. The input and output sizes
/// must be an even number. The algorithm is a counterpart of the resample function
/// in SciPy.
#[allow(dead_code)]
pub struct ResampleFft<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> ResampleFft<'a, crate::Initialized> {
    /// Sets the `outSize` parameter.
    ///
    /// the size of the output sequence. It needs to be even-sized.
    pub fn out_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("outSize", value)?;
        Ok(self)
    }
    /// Sets the `inSize` parameter.
    ///
    /// the size of the input sequence. It needs to be even-sized.
    pub fn in_size(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("inSize", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        ResampleFft<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(ResampleFft {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> ResampleFft<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `input`: input array
    pub fn compute(
        &mut self,
        input: impl crate::data::TryIntoDataContainer<crate::phantom::VectorFloat>,
    ) -> Result<ResampleFftResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("input", input)?;
        Ok(ResampleFftResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for ResampleFft<'a, crate::Initialized> {
    type Output = ResampleFft<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("ResampleFFT")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct ResampleFftResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> ResampleFftResult<'algorithm, 'result> {
    /// Get the `output` output from the computation result.
    ///
    /// # Description
    ///
    /// output resample array
    pub fn output(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("output")?)
    }
}

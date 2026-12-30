/// This algorithm returns a single vector from a given number of real values and/or
/// frames. Frames from different inputs are multiplexed onto a single stream in an
/// alternating fashion.
///
/// This algorithm throws an exception if the number of input reals (or
/// vector<real>) is less than the number specified in configuration parameters or
/// if the user tries to acces an input which has not been specified.
///
/// References:
///   [1] Multiplexer - Wikipedia, the free encyclopedia,
///   http://en.wikipedia.org/wiki/Multiplexer
#[allow(dead_code)]
pub struct Multiplexer<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Multiplexer<'a, crate::Initialized> {
    /// Sets the `numberVectorRealInputs` parameter.
    ///
    /// the number of inputs of type vector<Real> to multiplex
    pub fn number_vector_real_inputs(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberVectorRealInputs", value)?;
        Ok(self)
    }
    /// Sets the `numberRealInputs` parameter.
    ///
    /// the number of inputs of type Real to multiplex
    pub fn number_real_inputs(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("numberRealInputs", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<
        Multiplexer<'a, crate::Configured>,
        crate::algorithm::ConfigurationError,
    > {
        Ok(Multiplexer {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Multiplexer<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    pub fn compute(
        &mut self,
    ) -> Result<MultiplexerResult<'a, '_>, crate::algorithm::ComputeError> {
        Ok(MultiplexerResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Multiplexer<'a, crate::Initialized> {
    type Output = Multiplexer<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("Multiplexer")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct MultiplexerResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> MultiplexerResult<'algorithm, 'result> {
    /// Get the `data` output from the computation result.
    ///
    /// # Description
    ///
    /// the frame containing the input values and/or input frames
    pub fn data(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::VectorVectorFloat>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("data")?)
    }
}

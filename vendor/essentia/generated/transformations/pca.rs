/// This algorithm applies Principal Component Analysis based on the covariance
/// matrix of the signal.
///
/// References:
///   [1] Principal component analysis - Wikipedia, the free enciclopedia
///   http://en.wikipedia.org/wiki/Principal_component_analysis
#[allow(dead_code)]
pub struct Pca<'a, State = crate::Initialized> {
    algorithm: crate::algorithm::dynamic::Algorithm<'a, State>,
}
impl<'a> Pca<'a, crate::Initialized> {
    /// Sets the `dimensions` parameter.
    ///
    /// number of dimension to reduce the input to
    pub fn dimensions(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::Int>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("dimensions", value)?;
        Ok(self)
    }
    /// Sets the `namespaceOut` parameter.
    ///
    /// will save to this namespace in poolOut
    pub fn namespace_out(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("namespaceOut", value)?;
        Ok(self)
    }
    /// Sets the `namespaceIn` parameter.
    ///
    /// will look for this namespace in poolIn
    pub fn namespace_in(
        mut self,
        value: impl crate::data::TryIntoDataContainer<crate::phantom::String>,
    ) -> Result<Self, crate::algorithm::ParameterError> {
        self.algorithm.set_parameter("namespaceIn", value)?;
        Ok(self)
    }
    /// Configure the algorithm with the set parameters
    ///
    /// Returns a configured algorithm ready for computation.
    pub fn configure(
        self,
    ) -> Result<Pca<'a, crate::Configured>, crate::algorithm::ConfigurationError> {
        Ok(Pca {
            algorithm: self.algorithm.configure()?,
        })
    }
}
impl<'a> Pca<'a, crate::Configured> {
    /// Computes the algorithm with the given inputs.
    ///
    /// # Inputs
    /// * `pool_in`: the pool where to get the spectral contrast feature vectors
    pub fn compute(
        &mut self,
        pool_in: impl crate::data::TryIntoDataContainer<crate::phantom::Pool>,
    ) -> Result<PcaResult<'a, '_>, crate::algorithm::ComputeError> {
        self.algorithm.set_input("pool_in", pool_in)?;
        Ok(PcaResult {
            compute_result: self.algorithm.compute()?,
        })
    }
}
impl<'a> crate::algorithm::CreateAlgorithm<'a> for Pca<'a, crate::Initialized> {
    type Output = Pca<'a, crate::Initialized>;
    fn create(essentia: &'a crate::Essentia) -> Self::Output {
        let algorithm = essentia
            .create_from_name("PCA")
            .expect("Algorithm should be available");
        Self::Output { algorithm }
    }
}
#[allow(dead_code)]
pub struct PcaResult<'algorithm, 'result> {
    compute_result: crate::algorithm::dynamic::ComputeResult<'algorithm, 'result>,
}
impl<'algorithm, 'result> PcaResult<'algorithm, 'result> {
    /// Get the `poolOut` output from the computation result.
    ///
    /// # Description
    ///
    /// the pool where to store the transformed feature vectors
    pub fn pool_out(
        &self,
    ) -> Result<
        crate::DataContainer<'result, crate::phantom::Pool>,
        crate::algorithm::OutputError,
    > {
        Ok(self.compute_result.output("poolOut")?)
    }
}

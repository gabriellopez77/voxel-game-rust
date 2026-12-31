use std::mem;
use ash::vk;

use crate::render::core::vulkan_app::AshInstances;

use super::VulkanApp;
use super::vkutl;


pub struct SwapchainSupportDetails {
    pub capabilities: vk::SurfaceCapabilitiesKHR,
    pub formats: Vec<vk::SurfaceFormatKHR>,
    pub present_modes: Vec<vk::PresentModeKHR>,
}

pub struct SwapChainInfo {
    pub swapchain: vk::SwapchainKHR,

    pub extent: vk::Extent2D,
    pub surface_format: vk::SurfaceFormatKHR,
    pub present_mode: vk::PresentModeKHR,

    pub images: [vk::Image; vkutl::SWAPCHAIN_IMAGES_COUNT],
    pub images_views: [vk::ImageView; vkutl::SWAPCHAIN_IMAGES_COUNT],
    pub framebuffers: [vk::Framebuffer; vkutl::SWAPCHAIN_IMAGES_COUNT],

    pub depth_image: vk::Image,
    pub depth_image_view: vk::ImageView,
    pub depth_image_allocation: vk_mem::Allocation,
}

impl SwapChainInfo {
    pub fn new() -> Self {
        Self {
            swapchain: vk::SwapchainKHR::null(),

            extent: vk::Extent2D { width: 0, height: 0 },
            surface_format: vk::SurfaceFormatKHR::default(),
            present_mode: vk::PresentModeKHR::default(),

            images: [vk::Image::null(); vkutl::SWAPCHAIN_IMAGES_COUNT],
            images_views: [vk::ImageView::null(); vkutl::SWAPCHAIN_IMAGES_COUNT],
            framebuffers: [vk::Framebuffer::null(); vkutl::SWAPCHAIN_IMAGES_COUNT],

            depth_image: vk::Image::null(),
            depth_image_view: vk::ImageView::null(),
            depth_image_allocation: unsafe { mem::zeroed() },
        }
    }

    pub fn create(&mut self,
        width: i32,
        height: i32,
        ash_instances: &AshInstances,
        surface: vk::SurfaceKHR,
        physical_device: vk::PhysicalDevice,
        vma: &vk_mem::Allocator,
    ) {
        let support_details = SwapChainInfo::query_swapchain_support(ash_instances, surface, physical_device);

        assert!(support_details.capabilities.min_image_count <= vkutl::SWAPCHAIN_IMAGES_COUNT as u32, "SwapChain images count not supported");


        // choose the best settings for our swap chain

        // if the preferred format isn't available, just return the first one from the list
        self.surface_format = *support_details.formats.iter().find(|format|
            format.format == vk::Format::B8G8R8A8_UNORM && format.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
        ).unwrap_or(&support_details.formats[0]);

        // try to choose VK_PRESENT_MODE_MAILBOX_KHR mode
        // if isn't available just return FIFO mode (which is guaranteed to be available)
        self.present_mode = *support_details.present_modes.iter().find(|mode|
            **mode == vk::PresentModeKHR::MAILBOX
                ).unwrap_or(&if vkutl::V_SYNC { vk::PresentModeKHR::FIFO } else { vk::PresentModeKHR::IMMEDIATE });


        self.extent = if support_details.capabilities.current_extent.width != u32::MAX {
                support_details.capabilities.current_extent
            }
            else {
                let min_extent = support_details.capabilities.min_image_extent;
                let max_extent = support_details.capabilities.max_image_extent;

                // limits extent between min and max extents supported by the surface
                vk::Extent2D {
                    width: (width as u32).clamp(min_extent.width, max_extent.width),
                    height: (height as u32).clamp(min_extent.height, max_extent.height),
                }
            };

        let mut create_info = vk::SwapchainCreateInfoKHR::default();
        create_info.surface = surface;
        create_info.min_image_count = vkutl::SWAPCHAIN_IMAGES_COUNT as u32;
        create_info.image_format = self.surface_format.format;
        create_info.image_color_space = self.surface_format.color_space;
        create_info.image_extent = self.extent;
        create_info.image_array_layers = 1;
        create_info.image_usage = vk::ImageUsageFlags::COLOR_ATTACHMENT;
        create_info.image_sharing_mode = vk::SharingMode::EXCLUSIVE;
        create_info.pre_transform = support_details.capabilities.current_transform;
        create_info.composite_alpha = vk::CompositeAlphaFlagsKHR::OPAQUE;
        create_info.present_mode = self.present_mode;
        create_info.clipped = vk::TRUE;

        // create the swap chain
        self.swapchain = unsafe {
            ash_instances.swapchain.create_swapchain(&create_info, None).expect("Failed to create swap chain!")
        };


        // get swap chain images
        let images = unsafe {
            ash_instances.swapchain.get_swapchain_images(self.swapchain).expect("Error to get swapchain images")
        };

        for i in 0..vkutl::SWAPCHAIN_IMAGES_COUNT {
            self.images[i] = images[i];
        }

        for i in 0..vkutl::SWAPCHAIN_IMAGES_COUNT {
            self.images_views[i] = vkutl::create_image_view(
                ash_instances,
                images[i],
                self.surface_format.format,
                vk::ImageAspectFlags::COLOR
            );
        }


        // create depth image
        (self.depth_image, self.depth_image_allocation) = vkutl::create_image(
            vma,
            self.extent.width, self.extent.height,
            vk::Format::D32_SFLOAT,
            vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
            true
        );

        // create depth image view
        self.depth_image_view = vkutl::create_image_view(
            ash_instances,
            self.depth_image,
            vk::Format::D32_SFLOAT,
            vk::ImageAspectFlags::DEPTH
        );
    }

    pub fn create_framebuffers(&mut self, ash_instances: &AshInstances, render_pass: vk::RenderPass) {
        for i in 0..vkutl::SWAPCHAIN_IMAGES_COUNT {
            let attachments = [ self.images_views[i], self.depth_image_view ];

            let framebuffer_info = vk::FramebufferCreateInfo::default()
                .render_pass(render_pass)
                .attachments(&attachments)
                .width(self.extent.width)
                .height(self.extent.height)
                .layers(1);

            self.framebuffers[i] = unsafe {
                ash_instances.device.create_framebuffer(&framebuffer_info, None).expect("Failed to create framebuffer!")
            }
        }
    }

    pub fn destroy(&mut self, ash_instances: &AshInstances, vma: &vk_mem::Allocator) {
        unsafe {
            for i in 0..vkutl::SWAPCHAIN_IMAGES_COUNT {
               ash_instances.device.destroy_framebuffer(self.framebuffers[i], None);
               ash_instances.device.destroy_image_view(self.images_views[i], None);
            }

            // depth buffer
            ash_instances.device.destroy_image_view(self.depth_image_view, None);
            ash_instances.device.destroy_image(self.depth_image, None);
            vma.free_memory(&mut self.depth_image_allocation);

            ash_instances.swapchain.destroy_swapchain(self.swapchain, None);
        }
    }

    pub fn is_adequade(ash: &AshInstances, surface: vk::SurfaceKHR, physical_device: vk::PhysicalDevice) -> bool {
        let support_details = Self::query_swapchain_support(ash, surface, physical_device);

        return !support_details.formats.is_empty() && !support_details.present_modes.is_empty();
    }

    pub fn query_swapchain_support(
        ash: &AshInstances,
        surface: vk::SurfaceKHR,
        physical_device: vk::PhysicalDevice
    ) -> SwapchainSupportDetails {
        return unsafe { SwapchainSupportDetails {
            capabilities: ash.surface.get_physical_device_surface_capabilities(physical_device, surface).unwrap(),
            formats: ash.surface.get_physical_device_surface_formats(physical_device, surface).unwrap_or(Vec::new()),
            present_modes: ash.surface.get_physical_device_surface_present_modes(physical_device, surface).unwrap_or(Vec::new())
        }};
    }
}
